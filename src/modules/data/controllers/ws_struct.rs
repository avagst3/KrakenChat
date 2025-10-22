use std::{sync::Arc,collections::HashMap};
use tokio::sync::Mutex;
use tokio_tungstenite::{
    tungstenite::Message,
};
use super::ws_types::Sender;
use uuid::Uuid;
pub(super) struct ChannelManager{
    channels:Arc<Mutex<HashMap<String,Vec<Sender>>>>,
}

impl ChannelManager {
    pub fn new() -> Self {
        ChannelManager { channels: Arc::new(Mutex::new(HashMap::new())) }
    }

    fn create_existing_channel(&self) {
        todo!("Create a function that read the DB and create all the channel in the database")
    }

    async fn create(&self) -> String{
        let mut channels = self.channels.lock().await;
        let id = Uuid::new_v4().to_string();
        channels.insert(id.clone(), Vec::new());  
        id      
    }

    async fn add_user(&self,id:String,sender:Sender){
        let mut channels =self.channels.lock().await;
        if let Some(senders) =channels.get_mut(&id){
            senders.push(sender);
        }
    }

    async fn remove_user_from_channel(&self,id:String,sender:&Sender) {
        let mut channels = self.channels.lock().await;
        if let Some(senders) = channels.get_mut(&id){
            senders.retain(|s| s as *const _ != sender as *const _);
        }
    }

    async fn broadcast(&self,id:String,message:Message){
        let mut channels = self.channels.lock().await;
        if let Some(senders) = channels.get_mut(&id){
            for sender in senders.iter() {
                sender.send(message.clone()).expect("Failed to send message")
            }
        }
    }
}