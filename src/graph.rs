use std::collections::HashMap;

use async_trait::async_trait;
use tasksitter::{error, node::NodeValue, task::AsyncRunnable, workflow::WorkflowState};

use crate::service::Service;

pub struct ServiceTask {
    service: Service,
}

impl ServiceTask {
    pub fn new(service: Service) -> Self {
        Self { service }
    }
}

#[async_trait]
impl AsyncRunnable for ServiceTask {
    async fn run(&mut self, _arg: NodeValue) -> error::Result<NodeValue> {
        use std::process::Command;

        let output = Command::new("sh")
            .arg("-c")
            .arg(&self.service.command)
            .output();

        match output {
            Ok(output) => {
                print!("{}", String::from_utf8_lossy(&output.stdout));
                if !output.status.success() {
                    eprintln!("Command failed with status: {}", output.status);
                    return Err(error::NodeError::Generic("Fuck!".to_string()));
                }
            }
            Err(e) => {
                eprintln!("Failed to execute command: {}", e);
            }
        }
        Ok(NodeValue::Void)
    }
}

pub struct Graph {
    wf: tasksitter::workflow::Workflow,
}

impl Graph {
    pub fn new(services: Vec<Service>) -> Self {
        let mut service_map = HashMap::new();
        service_map.reserve(services.len());
        let mut index_map = HashMap::new();
        index_map.reserve(services.len());

        let mut i = 0;
        for service in services {
            index_map.insert(service.name.clone(), i);
            service_map.insert(service.name.clone(), service);
            i += 1;
        }
        let mut wf = tasksitter::workflow::Workflow::new();
        let mut nodes = HashMap::new();
        for (name, service) in service_map {
            let needs_indices: Vec<usize> = if let Some(needs) = &service.needs {
                needs
                    .iter()
                    .map(|need| index_map.get(need))
                    .filter_map(|idx| idx.copied())
                    .collect()
            } else {
                Vec::new()
            };
            let node = if needs_indices.is_empty() {
                tasksitter::node::Node::new(
                    tasksitter::task::Task::AsyncCustom(Box::new(ServiceTask::new(service))),
                    tasksitter::node::NextNode::None,
                )
            } else if needs_indices.len() == 1 {
                tasksitter::node::Node::new(
                    tasksitter::task::Task::AsyncCustom(Box::new(ServiceTask::new(service))),
                    tasksitter::node::NextNode::Single(needs_indices[0]),
                )
            } else {
                tasksitter::node::Node::new(
                    tasksitter::task::Task::AsyncCustom(Box::new(ServiceTask::new(service))),
                    tasksitter::node::NextNode::Multiple(needs_indices),
                )
            };
            nodes.insert(
                index_map
                    .get(&name)
                    .expect("must have an index at this point"),
                node,
            );
        }

        for i in 0..nodes.len() {
            let inserted_i = wf.add_node(nodes.remove(&i).expect("must have a node at this point"));
            assert!(inserted_i == i, "node indices must match");
        }

        Self { wf }
    }

    pub async fn run_next(&mut self) -> error::Result<tasksitter::workflow::WorkflowState> {
        self.wf.run_next().await
    }

    pub async fn run(&mut self) -> error::Result<()> {
        loop {
            let result = self.run_next().await;
            match result {
                Err(e) => {
                    eprintln!("Error occurred: {}", e);
                    return Err(e);
                }
                Ok(result) => {
                    if result == WorkflowState::Completed {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::Service;

    #[tokio::test]
    async fn test_graph_run() {
        let s1 = Service::new("echo 'hi'", "lion", "s1");
        let mut s2 = Service::new("echo 'poyo'", "lion", "s2");
        s2.needs = Some(vec!["s1".to_string()]);

        let services = vec![s1, s2];
        let mut graph = Graph::new(services);

        let result = graph.run().await;
        assert!(result.is_ok());
    }
}
