use serde::Deserialize;
use serde::Serialize;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Service {
    pub command: String,
    pub user: String,
    pub needs: Option<Vec<String>>,
    #[serde(skip)]
    pub name: String,
}

impl Service {
    pub fn new(command: &str, user: &str, name: &str) -> Self {
        Service {
            command: command.to_string(),
            user: user.to_string(),
            needs: None,
            name: name.to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct ServiceFile {
    service: Service,
}

impl ServiceFile {
    pub fn into_inner(mut self, name: &(impl ToString + ?Sized)) -> Service {
        self.service.name = name.to_string();
        self.service
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_service() {
        let test_yaml = r#"
Service:
    Command: /usr/bin/some_command
    User: 1000
"#;
        let service: ServiceFile = serde_yml::from_str(test_yaml).unwrap();
        let service = service.into_inner("TestService0");
        assert_eq!(service.command, "/usr/bin/some_command");
        assert_eq!(service.user, "1000");
        assert_eq!(service.name, "TestService0");
    }

    #[test]
    fn test_deserialize_service_with_name() {
        let test_yaml = r#"
Service:
    Command: /usr/bin/another_command
    User: "someuser"
"#;
        let service: ServiceFile = serde_yml::from_str(test_yaml).unwrap();
        let service = service.into_inner("TestService1");
        assert_eq!(service.command, "/usr/bin/another_command");
        assert_eq!(service.user, "someuser");
        assert_eq!(service.name, "TestService1");
    }

    #[test]
    fn test_deserialize_service_with_unquoted_name() {
        let test_yaml = r#"
Service:
    Command: /usr/bin/unquoted_command
    User: someuser
"#;
        let service: ServiceFile = serde_yml::from_str(test_yaml).unwrap();
        let service = service.into_inner("TestService2");
        assert_eq!(service.command, "/usr/bin/unquoted_command");
        assert_eq!(service.user, "someuser");
        assert_eq!(service.name, "TestService2");
    }

    #[test]
    fn test_deserialize_service_with_args_and_fancy_things() {
        let test_yaml = r#"
Service:
    Command: "/usr/bin/fancy_command --flag --option=value 'quoted arg' \"escaped\""
    User: "fancyuser"
"#;
        let service: ServiceFile = serde_yml::from_str(test_yaml).unwrap();
        let service = service.into_inner("TestService3");
        assert_eq!(
            service.command,
            "/usr/bin/fancy_command --flag --option=value 'quoted arg' \"escaped\""
        );
        assert_eq!(service.user, "fancyuser");
        assert_eq!(service.name, "TestService3");
    }

    #[test]
    fn test_deserialize_service_with_needs() {
        let test_yaml = r#"
Service:
    Command: /usr/bin/with_needed_by
    User: "userwithneededby"
    Needs:
      - "service1"
      - "service2"
      - "service3"
"#;
        let service: ServiceFile = serde_yml::from_str(test_yaml).unwrap();
        let service = service.into_inner("TestService4");
        assert_eq!(service.command, "/usr/bin/with_needed_by");
        assert_eq!(service.user, "userwithneededby");
        assert!(service.needs.is_some());
        let needs = service.needs.unwrap();
        assert_eq!(needs, vec!["service1", "service2", "service3"]);
        assert_eq!(service.name, "TestService4");
    }
}
