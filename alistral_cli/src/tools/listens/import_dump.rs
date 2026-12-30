use std::collections::HashMap;
use std::fs::File;
use std::io::BufRead as _;
use std::io::BufReader;

use clap::Parser;
use musicbrainz_db_lite::MBIDRedirection as _;
use musicbrainz_db_lite::models::listenbrainz::listen::Listen;
use musicbrainz_db_lite::models::listenbrainz::messybrainz_submission::MessybrainzSubmissionInsert;
use musicbrainz_db_lite::models::listenbrainz::msid_mapping::MsidMapping;
use musicbrainz_db_lite::models::musicbrainz::recording::Recording;
use musicbrainz_db_lite::models::musicbrainz::user::UserInsert;
use sequelles::InsertOrIgnore as _;
use sequelles::Selsert as _;
use serde::Deserialize;
use serde::Serialize;
use sqlx::Acquire as _;
use tracing::info;

use crate::ALISTRAL_CLIENT;
use crate::utils::user_inputs::UserInputParser;

/// Load a listen dump from the website
///
/// Allows to load an exported dump of you listens. This is may not be any faster than using the app.
///
/// You can get a listen dump [here](https://listenbrainz.org/settings/export/)
#[derive(Parser, Debug, Clone)]
pub struct ListenImportDumpCommand {
    /// Path to the dump file
    pub path: String,

    /// Name of the user to import those listens for
    #[clap(long)]
    pub username: Option<String>,
}

impl ListenImportDumpCommand {
    pub async fn run(&self) {
        // Variables
        let zip_path = UserInputParser::parse_file_path(&self.path);
        let username = UserInputParser::username_or_default(&self.username);
        let conn = &mut *ALISTRAL_CLIENT.get_conn().await;

        let zip_file = File::open(zip_path).expect("Couldn't access zip file.");
        let mut archive = zip::ZipArchive::new(zip_file).expect("Couldn't read zip file.");

        let mut import_trans = conn.begin().await.expect("Couldn't start transaction");

        // We read the zip file
        for i in 0..archive.len() {
            let file = archive.by_index(i).unwrap();

            let outpath = match file.enclosed_name() {
                Some(path) => path,
                None => continue,
            };

            // The file is a directory? Skip. We don't need to handle those
            if file.is_dir() {
                continue;
            }

            // The file is actually a listen?
            if outpath.to_string_lossy() == "feedback.jsonl"
                || outpath.to_string_lossy() == "pinned_recording.jsonl"
                || outpath.to_string_lossy() == "user.json"
            {
                continue;
            }

            println!("Saving {}", outpath.display());

            // Convert jsonl to json
            let content = BufReader::new(file).lines();

            // Then save the content
            let mut count = 0;
            let mut trans = import_trans
                .begin()
                .await
                .expect("Couldn't start transaction");
            for line in content {
                let line = line.expect("Couldn't read line");
                //println!("{line}");
                let data: ImportListen = serde_json::from_str(&line).unwrap_or_else(|err| {
                    panic!(
                        "Couldn't convert line #{} of {}. Error: {err}",
                        count + 1,
                        outpath.display()
                    )
                });

                data.save(&mut trans, &username)
                    .await
                    .expect("Couldn't save listen");
                count += 1;
            }
            trans.commit().await.expect("Couldn't save transaction");

            info!("Loaded {count} listens");
        }
        import_trans
            .commit()
            .await
            .expect("Couldn't save transaction");
    }
}

//TODO: #449 Move ImportListen to models
#[derive(Debug, Deserialize, Serialize)]
struct ImportListen {
    listened_at: f64,
    track_metadata: ImportListenMetaData,
}

#[derive(Debug, Deserialize, Serialize)]
struct ImportListenMetaData {
    track_name: String,
    artist_name: String,
    release_name: Option<String>,
    recording_msid: String,
    additional_info: HashMap<String, serde_json::Value>,
    mbid_mapping: Option<ImportListenMapping>,
}

#[derive(Debug, Deserialize, Serialize)]
struct ImportListenMapping {
    caa_id: Option<u64>,
    caa_release_mbid: Option<String>,
    artists: Vec<ImportListenMappingArtists>,
    artist_mbids: Vec<String>,
    release_mbid: Option<String>,
    recording_mbid: String,
    recording_name: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct ImportListenMappingArtists {
    artist_mbid: String,
    join_phrase: String,
    artist_credit_name: String,
}

impl ImportListen {
    pub async fn save(
        self,
        conn: &mut sqlx::SqliteConnection,
        user_name: &str,
    ) -> Result<(), crate::Error> {
        // First, get the user
        UserInsert::builder()
            .name(user_name)
            .build()
            .insert_or_ignore(&mut *conn)
            .await
            .unwrap();

        let user = UserInsert::builder()
            .name(user_name)
            .build()
            .selsert(&mut *conn)
            .await?;

        let data = serde_json::to_string(&self.track_metadata.additional_info)
            .expect("Crashing from serializing a serde::Value isn't possible");

        MessybrainzSubmissionInsert::builder()
            .msid(self.track_metadata.recording_msid.clone())
            .recording(self.track_metadata.track_name)
            .artist_credit(self.track_metadata.artist_name)
            .maybe_release(self.track_metadata.release_name)
            .build()
            .insert_or_ignore(&mut *conn)
            .await
            .unwrap();

        if let Some(mapping) = self.track_metadata.mbid_mapping {
            // First insert the mbid
            Recording::add_redirect_mbid(conn, &mapping.recording_mbid)
                .await
                .unwrap();

            MsidMapping::set_user_mapping(
                &mut *conn,
                user.id,
                self.track_metadata.recording_msid.clone(),
                mapping.recording_mbid.to_string(),
            )
            .await
            .unwrap();
        }

        let listen_duration = self
            .track_metadata
            .additional_info
            .get("duration")
            .and_then(|dur| match dur {
                serde_json::Value::Number(num) => num.as_i64(),
                serde_json::Value::String(string) => string.parse::<i64>().ok(),
                _ => None,
            });

        let listen = Listen {
            id: 0,
            // LB now handles fractional timestamps... Need to properly handle that in Listionaire
            listened_at: self.listened_at as i64,
            user: user_name.to_string(),
            recording_msid: self.track_metadata.recording_msid.clone(),
            data: Some(data),
            duration: listen_duration,
        };

        listen.upsert_listen(conn).await.unwrap();

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::ALISTRAL_CLIENT;
    use crate::tools::listens::import_dump::ListenImportDumpCommand;
    use musicbrainz_db_lite::models::listenbrainz::listen::Listen;

    #[sqlx::test]
    async fn load_listen_dump_test() {
        let cmd = ListenImportDumpCommand {
            path: "tests/data/listen_dump.zip".to_string(),
            username: Some("TestNova".to_string()),
        };

        cmd.run().await;

        //TODO: #451 Make sqlx prepare query macros in tests + Convert the queries
        let listen: Listen = sqlx::query_as("SELECT * FROM listens WHERE listened_at = 1705054374")
            .fetch_one(&mut *ALISTRAL_CLIENT.get_conn().await)
            .await
            .expect("This listen should exist");
        listen
            .get_recording_or_fetch_with_task(ALISTRAL_CLIENT.musicbrainz_db.clone())
            .await
            .expect("The listen should be mapped");
    }
}
