//! Enterprise-admin organization preference contract and validation.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sdkwork_utils_rust::serde_int64;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

pub const ENTERPRISE_ADMIN_PROXY_CREDENTIAL_CONFIGURED_ENV: &str =
    "SDKWORK_ENTERPRISE_ADMIN_PROXY_CREDENTIAL_CONFIGURED";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PreferenceType {
    Boolean,
    Text,
    TextOrArray,
    StringArray,
    NumberOrString,
}

#[derive(Clone, Copy)]
struct FieldDefinition {
    name: &'static str,
    value_type: PreferenceType,
    default: &'static str,
}

// This list is the compatibility allowlist shared with the API contract.
const FIELDS: &[FieldDefinition] = &[
    FieldDefinition {
        name: "allowViewAll",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "restrictExternalDepartment",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "visibilityPriority",
        value_type: PreferenceType::Text,
        default: "\"allow-first\"",
    },
    FieldDefinition {
        name: "visibleDepartments",
        value_type: PreferenceType::TextOrArray,
        default: "[]",
    },
    FieldDefinition {
        name: "visibilityExceptions",
        value_type: PreferenceType::TextOrArray,
        default: "[]",
    },
    FieldDefinition {
        name: "hideDepartments",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "hiddenDepartments",
        value_type: PreferenceType::TextOrArray,
        default: "[]",
    },
    FieldDefinition {
        name: "clientName",
        value_type: PreferenceType::Text,
        default: "\"SDKWork 企业版\"",
    },
    FieldDefinition {
        name: "brandColor",
        value_type: PreferenceType::Text,
        default: "\"#1677ff\"",
    },
    FieldDefinition {
        name: "welcomeTitle",
        value_type: PreferenceType::Text,
        default: "\"让 AI 成为你的工作伙伴\"",
    },
    FieldDefinition {
        name: "welcomeDescription",
        value_type: PreferenceType::Text,
        default: "\"连接企业知识、数据与工作流，在安全边界内完成每一次任务。\"",
    },
    FieldDefinition {
        name: "logoUrl",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "showAssistant",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "showKnowledge",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "showApps",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "showDrive",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "defaultLanding",
        value_type: PreferenceType::Text,
        default: "\"assistant\"",
    },
    FieldDefinition {
        name: "rememberLastPage",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "newMemberLanding",
        value_type: PreferenceType::Text,
        default: "\"welcome\"",
    },
    FieldDefinition {
        name: "defaultAssistant",
        value_type: PreferenceType::Text,
        default: "\"knowledge-assistant\"",
    },
    FieldDefinition {
        name: "assistantWebSearch",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "assistantMemory",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "assistantModel",
        value_type: PreferenceType::Text,
        default: "\"Claude Sonnet 4.5\"",
    },
    FieldDefinition {
        name: "allowExternalShare",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "shareApproval",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "shareLinkExpiry",
        value_type: PreferenceType::NumberOrString,
        default: "\"7d\"",
    },
    FieldDefinition {
        name: "allowGuestComment",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "windowsVersion",
        value_type: PreferenceType::Text,
        default: "\"2.8.0\"",
    },
    FieldDefinition {
        name: "macosVersion",
        value_type: PreferenceType::Text,
        default: "\"2.8.0\"",
    },
    FieldDefinition {
        name: "updatePolicy",
        value_type: PreferenceType::Text,
        default: "\"security-auto\"",
    },
    FieldDefinition {
        name: "allowBeta",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "releaseNotes",
        value_type: PreferenceType::Text,
        default: "\"优化企业知识检索与客户端启动性能。\"",
    },
    FieldDefinition {
        name: "enableAgents",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "enableConnectors",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "enableVoice",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "enableLocalFiles",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "featureScope",
        value_type: PreferenceType::Text,
        default: "\"everyone\"",
    },
    FieldDefinition {
        name: "featureDepartments",
        value_type: PreferenceType::TextOrArray,
        default: "[]",
    },
    FieldDefinition {
        name: "requireSso",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "requireMfa",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "sessionTimeout",
        value_type: PreferenceType::NumberOrString,
        default: "\"8h\"",
    },
    FieldDefinition {
        name: "blockUnknownDevice",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "securityNotification",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "adminLoginAlert",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "permissionChangeAlert",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "securityEmail",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "desktopWatermark",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "mobileWatermark",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "screenshotWatermark",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "watermarkContent",
        value_type: PreferenceType::Text,
        default: "\"name-department-time\"",
    },
    FieldDefinition {
        name: "clipboardRestriction",
        value_type: PreferenceType::Text,
        default: "\"paste-client-only\"",
    },
    FieldDefinition {
        name: "blockDownload",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "disableCache",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "companyName",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "companyDomain",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "companyIndustry",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "companyContact",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "contactEmail",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "companyAddress",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "companyWebsite",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "companyTaxId",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "showCompanyLogo",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "proxyEnabled",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "proxyProtocol",
        value_type: PreferenceType::Text,
        default: "\"HTTP\"",
    },
    FieldDefinition {
        name: "proxyHost",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "proxyPort",
        value_type: PreferenceType::NumberOrString,
        default: "\"8080\"",
    },
    FieldDefinition {
        name: "proxyUsername",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "proxyBypassLocal",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "networkMode",
        value_type: PreferenceType::Text,
        default: "\"public\"",
    },
    FieldDefinition {
        name: "allowedNetworks",
        value_type: PreferenceType::StringArray,
        default: "[]",
    },
    FieldDefinition {
        name: "blockUnknownIp",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "privateEndpoint",
        value_type: PreferenceType::Text,
        default: "\"\"",
    },
    FieldDefinition {
        name: "meteringMode",
        value_type: PreferenceType::Text,
        default: "\"credit\"",
    },
    FieldDefinition {
        name: "monthlyBudget",
        value_type: PreferenceType::NumberOrString,
        default: "\"\"",
    },
    FieldDefinition {
        name: "budgetAlert",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "budgetThreshold",
        value_type: PreferenceType::NumberOrString,
        default: "\"80%\"",
    },
    FieldDefinition {
        name: "allowOverage",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
    FieldDefinition {
        name: "emailNotification",
        value_type: PreferenceType::Boolean,
        default: "true",
    },
    FieldDefinition {
        name: "usageNotification",
        value_type: PreferenceType::Boolean,
        default: "false",
    },
];

/// All currently supported, non-secret preference field names.
pub fn enterprise_admin_preference_fields() -> impl Iterator<Item = &'static str> {
    FIELDS.iter().map(|field| field.name)
}

/// Validate every supplied field and reject unknown or secret-bearing keys.
pub fn validate_enterprise_admin_preference_values(
    values: &Map<String, Value>,
) -> Result<(), String> {
    for (name, value) in values {
        let definition = FIELDS
            .iter()
            .find(|field| field.name == name)
            .ok_or_else(|| format!("unknown enterprise admin preference field: {name}"))?;
        validate_preference_value(name, value, definition.value_type)?;
    }
    Ok(())
}

fn validate_preference_value(
    name: &str,
    value: &Value,
    value_type: PreferenceType,
) -> Result<(), String> {
    let valid = match value_type {
        PreferenceType::Boolean => value.is_boolean(),
        PreferenceType::Text => value.as_str().is_some_and(valid_text),
        PreferenceType::TextOrArray => {
            value.as_str().is_some_and(valid_text) || valid_string_array(value)
        }
        PreferenceType::StringArray => valid_string_array(value),
        PreferenceType::NumberOrString => {
            value.as_str().is_some_and(valid_text)
                || value
                    .as_f64()
                    .is_some_and(|number| number.is_finite() && number >= 0.0)
        }
    };
    if valid {
        Ok(())
    } else {
        Err(format!(
            "invalid value for enterprise admin preference field: {name}"
        ))
    }
}

fn valid_text(value: &str) -> bool {
    value.chars().count() <= 4096
}

fn valid_string_array(value: &Value) -> bool {
    value.as_array().is_some_and(|items| {
        items.len() <= 100
            && items.iter().all(|item| {
                item.as_str()
                    .is_some_and(|text| text.chars().count() <= 512)
            })
    })
}

/// Commercial defaults. The returned map always contains exactly 79 fields.
pub fn default_enterprise_admin_preference_values() -> Map<String, Value> {
    FIELDS
        .iter()
        .map(|field| {
            let value = serde_json::from_str(field.default)
                .expect("enterprise admin preference defaults must be valid JSON");
            (field.name.to_owned(), value)
        })
        .collect()
}

/// Pure partial merge. Omitted values retain the current/default value.
pub fn merge_enterprise_admin_preferences(
    current: &Map<String, Value>,
    patch: &Map<String, Value>,
) -> Result<Map<String, Value>, String> {
    validate_enterprise_admin_preference_values(current)?;
    validate_enterprise_admin_preference_values(patch)?;
    let mut merged = current.clone();
    for (name, value) in patch {
        merged.insert(name.clone(), value.clone());
    }
    Ok(merged)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnterpriseAdminPreferences {
    pub id: String,
    pub values: Map<String, Value>,
    #[serde(with = "serde_int64")]
    pub version: i64,
    pub updated_at: DateTime<Utc>,
    pub proxy_credential_configured: bool,
}

impl EnterpriseAdminPreferences {
    pub fn defaults(updated_at: DateTime<Utc>, proxy_credential_configured: bool) -> Self {
        Self {
            id: "current".to_owned(),
            values: default_enterprise_admin_preference_values(),
            version: 1,
            updated_at,
            proxy_credential_configured,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateEnterpriseAdminPreferencesRequest {
    pub values: Map<String, Value>,
    #[serde(
        default,
        deserialize_with = "deserialize_expected_version",
        serialize_with = "serde_int64::serialize"
    )]
    pub expected_version: i64,
}

fn deserialize_expected_version<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Version {
        String(String),
        Number(i64),
    }
    match Version::deserialize(deserializer)? {
        Version::String(value) => value.parse().map_err(serde::de::Error::custom),
        Version::Number(value) => Ok(value),
    }
}

/// Deployment metadata only: never read proxy credentials.
pub fn enterprise_admin_proxy_credential_configured() -> bool {
    std::env::var(ENTERPRISE_ADMIN_PROXY_CREDENTIAL_CONFIGURED_ENV)
        .ok()
        .is_some_and(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
}

/// Compare a full preference map with the compatibility field set.
pub fn enterprise_admin_preference_field_set(values: &Map<String, Value>) -> BTreeSet<&str> {
    values.keys().map(String::as_str).collect()
}

/// Stable field map used by contract tests and tooling.
pub fn enterprise_admin_preference_definitions() -> BTreeMap<&'static str, &'static str> {
    FIELDS
        .iter()
        .map(|field| (field.name, field.default))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const EXPECTED_FIELDS: &[&str] = &[
        "allowViewAll",
        "restrictExternalDepartment",
        "visibilityPriority",
        "visibleDepartments",
        "visibilityExceptions",
        "hideDepartments",
        "hiddenDepartments",
        "clientName",
        "brandColor",
        "welcomeTitle",
        "welcomeDescription",
        "logoUrl",
        "showAssistant",
        "showKnowledge",
        "showApps",
        "showDrive",
        "defaultLanding",
        "rememberLastPage",
        "newMemberLanding",
        "defaultAssistant",
        "assistantWebSearch",
        "assistantMemory",
        "assistantModel",
        "allowExternalShare",
        "shareApproval",
        "shareLinkExpiry",
        "allowGuestComment",
        "windowsVersion",
        "macosVersion",
        "updatePolicy",
        "allowBeta",
        "releaseNotes",
        "enableAgents",
        "enableConnectors",
        "enableVoice",
        "enableLocalFiles",
        "featureScope",
        "featureDepartments",
        "requireSso",
        "requireMfa",
        "sessionTimeout",
        "blockUnknownDevice",
        "securityNotification",
        "adminLoginAlert",
        "permissionChangeAlert",
        "securityEmail",
        "desktopWatermark",
        "mobileWatermark",
        "screenshotWatermark",
        "watermarkContent",
        "clipboardRestriction",
        "blockDownload",
        "disableCache",
        "companyName",
        "companyDomain",
        "companyIndustry",
        "companyContact",
        "contactEmail",
        "companyAddress",
        "companyWebsite",
        "companyTaxId",
        "showCompanyLogo",
        "proxyEnabled",
        "proxyProtocol",
        "proxyHost",
        "proxyPort",
        "proxyUsername",
        "proxyBypassLocal",
        "networkMode",
        "allowedNetworks",
        "blockUnknownIp",
        "privateEndpoint",
        "meteringMode",
        "monthlyBudget",
        "budgetAlert",
        "budgetThreshold",
        "allowOverage",
        "emailNotification",
        "usageNotification",
    ];

    #[test]
    fn defaults_cover_exact_compatibility_field_set() {
        let values = default_enterprise_admin_preference_values();
        assert_eq!(values.len(), 79);
        let actual: BTreeSet<_> = enterprise_admin_preference_field_set(&values)
            .into_iter()
            .collect();
        let expected: BTreeSet<_> = EXPECTED_FIELDS.iter().copied().collect();
        assert_eq!(actual, expected);
        assert_eq!(values["allowViewAll"], json!(true));
        assert_eq!(values["defaultLanding"], json!("assistant"));
        for field in [
            "companyName",
            "companyDomain",
            "companyIndustry",
            "companyContact",
            "contactEmail",
            "companyAddress",
            "companyWebsite",
            "companyTaxId",
        ] {
            assert_eq!(
                values[field],
                json!(""),
                "{field} must not contain seeded organization identity data"
            );
        }
        assert!(values.get("proxyPassword").is_none());
        assert!(values.get("proxyToken").is_none());
        assert!(values.get("proxyKey").is_none());
    }

    #[test]
    fn partial_merge_preserves_omitted_fields_and_is_pure() {
        let current = default_enterprise_admin_preference_values();
        let original = current.clone();
        let patch = Map::from_iter([
            ("clientName".to_owned(), json!("Acme")),
            ("visibleDepartments".to_owned(), json!(["Engineering"])),
        ]);
        let merged = merge_enterprise_admin_preferences(&current, &patch).unwrap();
        assert_eq!(current, original);
        assert_eq!(merged["clientName"], json!("Acme"));
        assert_eq!(merged["brandColor"], current["brandColor"]);
        assert_eq!(merged.len(), 79);
    }

    #[test]
    fn rejects_unknown_and_secret_fields() {
        for name in [
            "unknownField",
            "proxyPassword",
            "proxyToken",
            "proxyKey",
            "proxySecret",
        ] {
            let patch = Map::from_iter([(name.to_owned(), json!("secret"))]);
            assert!(
                validate_enterprise_admin_preference_values(&patch).is_err(),
                "{name}"
            );
        }
    }

    #[test]
    fn validates_types_text_and_array_bounds() {
        for (name, value) in [
            ("allowViewAll", json!("true")),
            ("clientName", json!(true)),
            ("proxyPort", json!(-1)),
            ("visibleDepartments", json!([1])),
            ("allowedNetworks", Value::Array(vec![json!("x"); 101])),
            ("welcomeDescription", json!("x".repeat(4097))),
            ("allowedNetworks", json!(["x".repeat(513)])),
        ] {
            let patch = Map::from_iter([(name.to_owned(), value)]);
            assert!(
                validate_enterprise_admin_preference_values(&patch).is_err(),
                "{name}"
            );
        }
        let valid = Map::from_iter([
            ("proxyPort".to_owned(), json!(8080)),
            ("visibleDepartments".to_owned(), json!(["Engineering"])),
            ("allowedNetworks".to_owned(), json!(["203.0.113.0/24"])),
        ]);
        assert!(validate_enterprise_admin_preference_values(&valid).is_ok());
    }

    #[test]
    fn response_uses_int64_string_and_expected_version_accepts_both_wire_forms() {
        let response = EnterpriseAdminPreferences::defaults(Utc::now(), false);
        let value = serde_json::to_value(response).unwrap();
        assert_eq!(value["version"], json!("1"));
        let string_request: UpdateEnterpriseAdminPreferencesRequest =
            serde_json::from_value(json!({"values": {}, "expectedVersion": "2"})).unwrap();
        let number_request: UpdateEnterpriseAdminPreferencesRequest =
            serde_json::from_value(json!({"values": {}, "expectedVersion": 2})).unwrap();
        assert_eq!(string_request.expected_version, 2);
        assert_eq!(number_request.expected_version, 2);
        assert!(
            serde_json::from_value::<UpdateEnterpriseAdminPreferencesRequest>(
                json!({"values": {}, "expectedVersion": 0}),
            )
            .is_ok(),
            "service owns range validation"
        );
    }
}
