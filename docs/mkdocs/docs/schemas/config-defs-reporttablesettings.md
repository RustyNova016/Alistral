# Untitled object in Config Schema

```txt
path#/$defs/ReportTableSettings
```



| Abstract            | Extensible | Status         | Identifiable | Custom Properties | Additional Properties | Access Restrictions | Defined In                                                                        |
| :------------------ | :--------- | :------------- | :----------- | :---------------- | :-------------------- | :------------------ | :-------------------------------------------------------------------------------- |
| Can be instantiated | No         | Unknown status | No           | Forbidden         | Allowed               | none                | [config.schema.json\*](../../../../out/config.schema.json "open original schema") |

## ReportTableSettings Type

`object` ([Details](config-defs-reporttablesettings.md))

# ReportTableSettings Properties

| Property                 | Type      | Required | Nullable       | Defined by                                                                                                               |
| :----------------------- | :-------- | :------- | :------------- | :----------------------------------------------------------------------------------------------------------------------- |
| [row\_count](#row_count) | `integer` | Required | cannot be null | [Config](config-defs-reporttablesettings-properties-row_count.md "path#/$defs/ReportTableSettings/properties/row_count") |

## row\_count



`row_count`

* is required

* Type: `integer`

* cannot be null

* defined in: [Config](config-defs-reporttablesettings-properties-row_count.md "path#/$defs/ReportTableSettings/properties/row_count")

### row\_count Type

`integer`

### row\_count Constraints

**minimum**: the value of this number must greater than or equal to: `0`

**unknown format**: the value of this string must follow the format: `uint`
