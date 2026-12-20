use super::{Client, wrap_request};
use crate::error::Result;
use crate::models::PostReach;
use crate::params::Param;
use serde_json::Value;

pub struct Stats<'a> {
    client: &'a Client,
}

wrap_request!(StatsGet);
wrap_request!(PostReachList);

impl<'a> Stats<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn get(&self, group_id: impl Param) -> StatsGet<'a> {
        StatsGet::new(self.client, "stats.get").param("group_id", group_id)
    }

    pub fn post_reach<I>(&self, owner_id: impl Param, post_ids: I) -> PostReachList<'a>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        PostReachList::new(self.client, "stats.getPostReach")
            .param("owner_id", owner_id)
            .param_list("post_ids", post_ids)
    }

    pub async fn track_visitor(&self, kind: impl Into<String>) -> Result<bool> {
        self.client
            .request("stats.trackVisitor")
            .param("type", kind.into())
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }
}

impl<'a> StatsGet<'a> {
    pub fn from(self, timestamp: impl Param) -> Self {
        self.param("timestamp_from", timestamp)
    }

    pub fn to(self, timestamp: impl Param) -> Self {
        self.param("timestamp_to", timestamp)
    }

    pub fn interval(self, interval: impl Param) -> Self {
        self.param("interval", interval)
    }

    pub fn intervals_count(self, count: impl Param) -> Self {
        self.param("intervals_count", count)
    }

    pub fn filters<I>(self, filters: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("filters", filters)
    }

    pub fn stats_groups<I>(self, groups: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("stats_groups", groups)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub async fn send_stats(self) -> Result<Vec<Value>> {
        self.0.send_as().await
    }
}

impl<'a> PostReachList<'a> {
    pub async fn send_reach(self) -> Result<Vec<PostReach>> {
        self.0.send_as().await
    }
}
