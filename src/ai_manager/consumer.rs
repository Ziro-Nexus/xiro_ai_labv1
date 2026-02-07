use reqwest::Client;
use super::models::*;

pub struct Communicator {
    ai_service_url: String,
    api_key: String,
    model: String,
    client: Client
}

impl Communicator {
    pub fn new(ai_service_url: String, api_key: String, model: String) -> Self {
        Communicator {
            ai_service_url,
            api_key,
            model,
            client: Client::new()
        }
    }

    pub fn create_user_msg(&self, content: &str) -> Message {
        Message {
            role: "user".to_string(),
            content: content.to_string()
        }
    }

    pub fn create_ia_msg(&self, content: &str) -> Message {
        Message {
            role: "assistant".to_string(),
            content: content.to_string()
        }
    }

    pub async fn talk(&self, messages: Vec<Message>) -> Result<ChatCompletion, reqwest::Error> {
        let request_body = serde_json::json!({
            "model": self.model,
            "messages": messages
        });

        let response = self.client.post(&self.ai_service_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request_body)
            .send().await.unwrap()
            .json::<ChatCompletion>().await?;

        Ok(response)
    }

    pub async fn test_talk(&self, messages: Vec<Message>)  {
        let request_body = serde_json::json!({
            "model": self.model,
            "messages": messages
        });

        let response = self.client.post(&self.ai_service_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request_body)
            .send().await.unwrap();

        println!("Status: {}", response.status());
        let response_text = response.text().await.unwrap();
        println!("Response Text: {}", response_text);

    }
}
