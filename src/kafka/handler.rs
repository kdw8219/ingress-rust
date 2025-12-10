use rdkafka::{Message, message::OwnedMessage};

use crate::db::timescale;
use crate::domain::heartbeat;
use crate::domain::pos;
use crate::domain::status;
use anyhow::Result;
use crate::config::configs::TimeSeriesConfig;

pub struct DataHandler {
    timescale_handler: timescale::TimescaleHandler
}

impl DataHandler {
    pub async fn create_handler(ts_config: TimeSeriesConfig) -> Result<Self, anyhow::Error> {
        let time_scaler = timescale::TimescaleHandler::create_handler(ts_config).await?;
        
        Ok(
            Self {
                timescale_handler: time_scaler,
            }
        )
    }

    pub async fn handling_data(&self, msg:OwnedMessage) -> Result<()> {

        if let Some(payload) = msg.payload(){
            let topic = msg.topic();
            let data = msg.payload().map(|s| String::from_utf8_lossy(s)
                                                .to_string())
                                                .unwrap_or_default();

            println!("topic: {}", topic);
            println!("data: {}", data);

            //topic 기준으로 데이터 쪼개기
            if topic == "robot-heartbeat" {
                println!("previously insert heartbeat");
                let hb: heartbeat::Heartbeat = serde_json::from_str(&data)?;
                println!("try to insert heartbeat");
                self.timescale_handler.insert_heartbeat(hb).await;
                println!("end to insert heartbeat");
            }
            else if topic == "robot-position" {
                println!("previously insert position");
                let pos: pos::Pos = serde_json::from_str(&data)?;
                self.timescale_handler.insert_pos(pos).await;
                println!("end to insert position");
            }
            else if topic == "robot-status" {
                println!("previously insert status");
                let st: status::Status = serde_json::from_str(&data)?;
                self.timescale_handler.insert_status(st).await;
                println!("end to insert status");
            }
            else {
                println!("Unsupported topic: {}", topic);            
            }
        }
        else {
            println!("No payload!")
        }

        Ok(())
    }
}

