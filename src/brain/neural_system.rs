use std::collections::HashMap;

use crate::ai_manager::{consumer::Communicator, models::Message};

pub struct BrainSession {
    pub session_name: String,
    pub session_id: String,
    pub context: String,
    pub history: Vec<Message>,
}


pub struct XiroAIBrain {
    pub sessions: HashMap<String, BrainSession>,
    pub communicator: Communicator,
}

impl XiroAIBrain {
    pub fn new(communicator: Communicator) -> Self {
        XiroAIBrain {
            sessions: HashMap::new(),
            communicator,
        }
    }

    pub fn list_sessions(&self) -> Vec<String> {
        self.sessions.keys().cloned().collect()
    }

    pub async fn create_session(&mut self, session_name: String, context: String) -> String {
        let session_id = format!("session_{}", self.sessions.len() + 1);
        let session = BrainSession {
            session_name,
            session_id: session_id.clone(),
            context,
            history: Vec::new(),
        };
        self.sessions.insert(session_id.clone(), session);
        let context = self.communicator.create_user_msg(self.sessions.get(&session_id).unwrap().context.as_str());
        self.sessions.get_mut(&session_id).unwrap().history.push(context);
        session_id
    }

    pub async fn talk(&mut self, session_id: String, user_message: String) -> Option<String> {
        if let Some(session) = self.sessions.get_mut(&session_id) {
            let msg = self.communicator.create_user_msg(user_message.as_str());
            session.history.push(msg.clone());
            let response = self.communicator.talk(session.history.clone()).await.unwrap();
            let ai_response = response.choices[0].message.content.clone();
            session.history.push(Message {
                role: "assistant".to_string(),
                content: ai_response.clone(),
            });
            Some(ai_response)
        } else {
            None
        }
    }
}

