# Untitled object in Config Schema

```txt
path#/$defs/AllTimeChangesReleases
```



| Abstract            | Extensible | Status         | Identifiable | Custom Properties | Additional Properties | Access Restrictions | Defined In                                                                        |
| :------------------ | :--------- | :------------- | :----------- | :---------------- | :-------------------- | :------------------ | :-------------------------------------------------------------------------------- |
| Can be instantiated | No         | Unknown status | No           | Forbidden         | Allowed               | none                | [config.schema.json\*](../../../../out/config.schema.json "open original schema") |

## AllTimeChangesReleases Type

`object` ([Details](config-defs-alltimechangesreleases.md))

# AllTimeChangesReleases Properties

| Property                           | Type     | Required | Nullable       | Defined by                                                                                                  |
| :--------------------------------- | :------- | :------- | :------------- | :---------------------------------------------------------------------------------------------------------- |
| [table\_settings](#table_settings) | `object` | Optional | cannot be null | [Config](config-defs-reporttablesettings.md "path#/$defs/AllTimeChangesReleases/properties/table_settings") |

## table\_settings



`table_settings`

* is optional

* Type: `object` ([Details](config-defs-reporttablesettings.md))

* cannot be null

* defined in: [Config](config-defs-reporttablesettings.md "path#/$defs/AllTimeChangesReleases/properties/table_settings")

### table\_settings Type

`object` ([Details](config-defs-reporttablesettings.md))

### table\_settings Default Value

The default value is:

```json
{
  "row_count": 20
}
```
