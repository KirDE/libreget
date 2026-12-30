use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformConfig {
    pub id: String,
    pub name: String,
    pub color: String,
    pub icon: String,
    pub login_methods: Vec<LoginMethodConfig>,
    pub commands: PlatformCommandsConfig,
    pub features: PlatformFeaturesConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginMethodConfig {
    pub method_type: String,
    pub command: String,
    pub extra_fields: Vec<ExtraFieldConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraFieldConfig {
    pub key: String,
    pub label: String,
    pub placeholder: String,
    pub field_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformCommandsConfig {
    pub check_session: String,
    pub logout: String,
    pub list: String,
    pub refresh: String,
    pub download: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curriculum: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PlatformFeaturesConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha_event: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_search: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_arg_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_returns_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_subtitle_field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_display: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub string_ids: Option<bool>,
}

fn creds_method(cmd: &str) -> LoginMethodConfig {
    LoginMethodConfig {
        method_type: "credentials".to_string(),
        command: cmd.to_string(),
        extra_fields: vec![
            ExtraFieldConfig {
                key: "email".to_string(),
                label: "Email".to_string(),
                placeholder: "user@example.com".to_string(),
                field_type: "text".to_string(),
            },
            ExtraFieldConfig {
                key: "password".to_string(),
                label: "Password".to_string(),
                placeholder: "••••••••".to_string(),
                field_type: "password".to_string(),
            },
        ],
    }
}

fn token_method(cmd: &str) -> LoginMethodConfig {
    LoginMethodConfig {
        method_type: "token".to_string(),
        command: cmd.to_string(),
        extra_fields: vec![ExtraFieldConfig {
            key: "token".to_string(),
            label: "Bearer Token".to_string(),
            placeholder: "eyJhbGciOi...".to_string(),
            field_type: "text".to_string(),
        }],
    }
}

fn cookies_method(cmd: &str) -> LoginMethodConfig {
    LoginMethodConfig {
        method_type: "cookies".to_string(),
        command: cmd.to_string(),
        extra_fields: vec![ExtraFieldConfig {
            key: "cookies".to_string(),
            label: "Cookies".to_string(),
            placeholder: "Paste cookies or JSON...".to_string(),
            field_type: "textarea".to_string(),
        }],
    }
}

fn hidden_field(key: &str, label: &str, placeholder: &str) -> ExtraFieldConfig {
    ExtraFieldConfig {
        key: key.to_string(),
        label: label.to_string(),
        placeholder: placeholder.to_string(),
        field_type: "hidden".to_string(),
    }
}

pub fn all_platforms() -> Vec<PlatformConfig> {
    vec![
        PlatformConfig {
            id: "hotmart".to_string(),
            name: "Hotmart".to_string(),
            color: "#F04E23".to_string(),
            icon: "hotmart".to_string(),
            login_methods: vec![
                LoginMethodConfig {
                    method_type: "browser".to_string(),
                    command: "hotmart_set_cookies".to_string(),
                    extra_fields: vec![
                        hidden_field("url", "Login URL", "https://consumer.hotmart.com/"),
                        hidden_field(
                            "cookie_domains",
                            "Cookie Domains",
                            ".hotmart.com,.sso.hotmart.com,.consumer.hotmart.com",
                        ),
                        hidden_field("success_url", "Success URL", "consumer.hotmart.com"),
                        hidden_field(
                            "wait_for_cookie",
                            "Wait For Cookie",
                            "oidc.user:*|hmVlcIntegration",
                        ),
                    ],
                },
                LoginMethodConfig {
                    method_type: "cookies".to_string(),
                    command: "hotmart_set_cookies".to_string(),
                    extra_fields: vec![],
                },
                token_method("hotmart_login_token"),
            ],
            commands: PlatformCommandsConfig {
                check_session: "hotmart_check_session".to_string(),
                logout: "hotmart_logout".to_string(),
                list: "hotmart_list_courses".to_string(),
                refresh: "hotmart_refresh_courses".to_string(),
                download: "start_course_download".to_string(),
                cancel: Some("cancel_course_download".to_string()),
                search: None,
                curriculum: None,
            },
            features: PlatformFeaturesConfig {
                captcha_event: Some("hotmart-auth-captcha".to_string()),
                item_subtitle_field: Some("price".to_string()),
                ..Default::default()
            },
        },
        PlatformConfig {
            id: "udemy".to_string(),
            name: "Udemy".to_string(),
            color: "#A435F0".to_string(),
            icon: "udemy".to_string(),
            login_methods: vec![cookies_method("udemy_login_cookies")],
            commands: PlatformCommandsConfig {
                check_session: "udemy_check_session".to_string(),
                logout: "udemy_logout".to_string(),
                list: "udemy_list_courses".to_string(),
                refresh: "udemy_refresh_courses".to_string(),
                download: "start_udemy_course_download".to_string(),
                cancel: Some("cancel_udemy_course_download".to_string()),
                search: None,
                curriculum: Some("udemy_get_curriculum".to_string()),
            },
            features: PlatformFeaturesConfig {
                item_subtitle_field: Some("num_published_lectures".to_string()),
                ..Default::default()
            },
        },
        PlatformConfig {
            id: "kiwify".to_string(),
            name: "Kiwify".to_string(),
            color: "#22C55E".to_string(),
            icon: "kiwify".to_string(),
            login_methods: vec![
                creds_method("kiwify_login"),
                token_method("kiwify_login_token"),
            ],
            commands: PlatformCommandsConfig {
                check_session: "kiwify_check_session".to_string(),
                logout: "kiwify_logout".to_string(),
                list: "kiwify_list_courses".to_string(),
                refresh: "kiwify_refresh_courses".to_string(),
                download: "start_kiwify_course_download".to_string(),
                cancel: None,
                search: None,
                curriculum: None,
            },
            features: Default::default(),
        },
        PlatformConfig {
            id: "skool".to_string(),
            name: "Skool".to_string(),
            color: "#F59E0B".to_string(),
            icon: "skool".to_string(),
            login_methods: vec![
                creds_method("skool_login"),
                token_method("skool_login_token"),
            ],
            commands: PlatformCommandsConfig {
                check_session: "skool_check_session".to_string(),
                logout: "skool_logout".to_string(),
                list: "skool_list_groups".to_string(),
                refresh: "skool_refresh_groups".to_string(),
                download: "start_skool_course_download".to_string(),
                cancel: None,
                search: None,
                curriculum: None,
            },
            features: Default::default(),
        },
    ]
}

pub fn get_platform_config(id: &str) -> Option<PlatformConfig> {
    all_platforms().into_iter().find(|p| p.id == id)
}
