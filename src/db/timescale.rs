use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
use anyhow::Result;

use crate::domain::heartbeat;
use crate::domain::pos;
use crate::domain::status;
use crate::config::configs::TimeSeriesConfig;
use chrono::{DateTime, Utc};


pub struct TimescaleHandler {
    pool: Pool<Postgres>
}

impl TimescaleHandler {
    pub async  fn create_handler(ts_config:TimeSeriesConfig) -> Result<TimescaleHandler, anyhow::Error> {

        let url = format!(
            "postgres://{}:{}@{}:{}/{}",
            ts_config.user,
            ts_config.password,
            ts_config.host,
            ts_config.port,
            ts_config.dbname,
        );

        let pool = PgPoolOptions::new()
                        .max_connections(10)
                        .min_connections(2)
                        .acquire_timeout(std::time::Duration::from_secs(5))
                        .idle_timeout(std::time::Duration::from_secs(600))
                        .max_lifetime(std::time::Duration::from_secs(18000))
                        .connect(&url)
                        .await?;
        Ok(
            Self {
                pool:pool,
            }
        )
    }

    pub async fn insert_heartbeat(&self, hb:heartbeat::Heartbeat) -> Result<()> {
        println!("start to insert heartbeat");

        let naive = chrono::NaiveDateTime::parse_from_str(
            &hb.timestamp,
            "%Y-%m-%dT%H:%M:%S%.f",
        )?;
        let ts: chrono::DateTime<chrono::Utc> = chrono::DateTime::<Utc>::from_utc(naive, Utc);
        //heart beat은 batch insert 하면 안된다.
        if let Err(e) = sqlx::query(
            r#"
            INSERT INTO robot_heartbeat (robot_id, is_alive, timestamp)
            VALUES ($1, $2, $3)
            "#
        )
        .bind(&hb.robot_id)
        .bind(hb.is_alive)
        .bind(ts)
        .execute(&self.pool)
        .await
        {
            eprintln!("❌ Insert failed but ignored: {:?}", e);
        }

        println!("End to insert heartbeat");
        Ok(())
    }

    pub async fn insert_pos(&self, pos:pos::Pos) -> Result<()> {
        println!("start to insert position");

        let naive = chrono::NaiveDateTime::parse_from_str(
            &pos.timestamp,
            "%Y-%m-%dT%H:%M:%S%.f",
        )?;
        let ts: chrono::DateTime<chrono::Utc> = chrono::DateTime::<Utc>::from_utc(naive, Utc);
        //heart beat은 batch insert 하면 안된다.
        if let Err(e) = sqlx::query(
            r#"
            INSERT INTO robot_pos (robot_id, x, y, z, orig_x, orig_y, orig_z, orig_w, linear_speed, angular_speed, timestamp)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#
        )
        .bind(&pos.robot_id)
        .bind(&pos.x)
        .bind(&pos.y)
        .bind(&pos.z)
        .bind(&pos.orig_x)
        .bind(&pos.orig_y)
        .bind(&pos.orig_z)
        .bind(&pos.orig_w)
        .bind(&pos.linear_speed)
        .bind(&pos.angular_speed)
        .bind(ts)
        .execute(&self.pool)
        .await
        {
            eprintln!("❌ Insert failed but ignored: {:?}", e);
        }

        println!("End to insert position");
        Ok(())
    }

    pub async fn insert_status(&self, st:status::Status) -> Result<()> {
        println!("start to insert status");

        let naive = chrono::NaiveDateTime::parse_from_str(
            &st.timestamp,
            "%Y-%m-%dT%H:%M:%S%.f",
        )?;
        let ts: chrono::DateTime<chrono::Utc> = chrono::DateTime::<Utc>::from_utc(naive, Utc);
        //heart beat은 batch insert 하면 안된다.
        if let Err(e) = sqlx::query(
            r#"
            INSERT INTO robot_status (robot_id, battery, status, error, timestamp)
            VALUES ($1, $2, $3, $4, $5)
            "#
        )
        .bind(&st.robot_id)
        .bind(&st.battery)
        .bind(&st.status)
        .bind(&st.error)
        .bind(ts)
        .execute(&self.pool)
        .await
        {
            eprintln!("❌ Insert failed but ignored: {:?}", e);
        }

        println!("End to insert heartbeat");
        Ok(())
    }

}