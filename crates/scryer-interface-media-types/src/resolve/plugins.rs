use crate::types::plugins::*;
use scryer_domain::{
    ConditionOp, ConfigFieldRole, ConfigFieldType, ConfigFieldValueSource, FieldCondition,
};

impl PluginConfigFieldTypeValue {
    pub fn from_domain(value: ConfigFieldType) -> Self {
        match value {
            ConfigFieldType::String => Self::String,
            ConfigFieldType::Password => Self::Password,
            ConfigFieldType::Multiline => Self::Multiline,
            ConfigFieldType::Bool => Self::Bool,
            ConfigFieldType::Select => Self::Select,
            ConfigFieldType::FilteredSelect => Self::FilteredSelect,
            ConfigFieldType::Number => Self::Number,
            ConfigFieldType::Path => Self::Path,
            ConfigFieldType::Tag => Self::Tag,
            ConfigFieldType::Info => Self::Info,
        }
    }
}

impl PluginConfigValueSourceValue {
    pub fn from_domain(value: ConfigFieldValueSource) -> Self {
        match value {
            ConfigFieldValueSource::User => Self::User,
            ConfigFieldValueSource::HostBinding => Self::HostBinding,
        }
    }
}

impl PluginConfigFieldRoleValue {
    pub fn from_domain(value: ConfigFieldRole) -> Self {
        match value {
            ConfigFieldRole::ConnectionUrl => Self::ConnectionUrl,
            ConfigFieldRole::LoginChallengeAnswer => Self::LoginChallengeAnswer,
        }
    }
}

impl PluginConditionOpValue {
    pub fn from_domain(value: ConditionOp) -> Self {
        match value {
            ConditionOp::Eq => Self::Eq,
            ConditionOp::Ne => Self::Ne,
            ConditionOp::In => Self::In,
            ConditionOp::NotIn => Self::NotIn,
            ConditionOp::NonEmpty => Self::NonEmpty,
        }
    }
}

impl PluginFieldConditionPayload {
    pub fn from_domain(condition: FieldCondition) -> Self {
        Self {
            key: condition.key,
            op: PluginConditionOpValue::from_domain(condition.op),
            values: condition.values,
        }
    }
}
