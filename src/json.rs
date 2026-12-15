//! Machine-readable output for launchers and editors that draw their own pickers.

use anyhow::{bail, Result};
use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::fzf::fetch_all_runs;
use crate::github::GithubClient;
use crate::models::{Conclusion, Job, RunStatus, Step, WorkflowRun};
use crate::ui::theme;

/// One workflow run as printed by `gha json runs`.
#[derive(Serialize)]
pub struct RunItem {
    pub repo: String,
    pub workflow: Option<String>,
    pub branch: Option<String>,
    pub event: String,
    pub actor: String,
    pub run_id: u64,
    pub run_number: u64,
    pub status: RunStatus,
    pub conclusion: Option<Conclusion>,
    pub updated_at: DateTime<Utc>,
    /// Time since the last update, as the TUI shows it ("4m", "2h").
    pub age: String,
    pub url: String,
}

/// One job of a run, with its steps, as printed by `gha json jobs`.
#[derive(Serialize)]
pub struct JobItem {
    pub name: String,
    pub status: RunStatus,
    pub conclusion: Option<Conclusion>,
    /// Elapsed time as the TUI shows it; `None` until the job starts.
    pub duration: Option<String>,
    pub url: String,
    pub steps: Vec<StepItem>,
}

/// One step of a job.
#[derive(Serialize)]
pub struct StepItem {
    pub name: String,
    pub status: RunStatus,
    pub conclusion: Option<Conclusion>,
    pub duration: Option<String>,
}

impl From<&WorkflowRun> for RunItem {
    fn from(run: &WorkflowRun) -> Self {
        Self {
            repo: run.repository.full_name.clone(),
            workflow: run.name.clone(),
            branch: run.head_branch.clone(),
            event: run.event.clone(),
            actor: run.actor.login.clone(),
            run_id: run.id,
            run_number: run.run_number,
            status: run.status,
            conclusion: run.conclusion,
            updated_at: run.updated_at,
            age: theme::format_relative_time(run.updated_at),
            url: run.html_url.clone(),
        }
    }
}

impl From<&Job> for JobItem {
    fn from(job: &Job) -> Self {
        Self {
            name: job.name.clone(),
            status: job.status,
            conclusion: job.conclusion,
            duration: duration(job.started_at, job.completed_at),
            url: job.html_url.clone(),
            steps: job.steps.iter().flatten().map(StepItem::from).collect(),
        }
    }
}

impl From<&Step> for StepItem {
    fn from(step: &Step) -> Self {
        Self {
            name: step.name.clone(),
            status: step.status,
            conclusion: step.conclusion,
            duration: duration(step.started_at, step.completed_at),
        }
    }
}

fn duration(started: Option<DateTime<Utc>>, completed: Option<DateTime<Utc>>) -> Option<String> {
    started.map(|_| theme::format_duration(started, completed))
}

/// Prints the recent runs of `repos` as one JSON array, newest first.
/// No runs prints `[]`; repos whose fetch fails are left out, as in the fzf picker.
pub async fn print_runs(client: &GithubClient, repos: &[String]) -> Result<()> {
    if repos.is_empty() {
        bail!("No repos to search.");
    }
    let runs = fetch_all_runs(client, repos).await;
    let items: Vec<RunItem> = runs.iter().map(RunItem::from).collect();
    println!("{}", serde_json::to_string(&items)?);
    Ok(())
}

/// Prints the jobs of run `run_id` in `repo` (owner/name) as one JSON array.
pub async fn print_jobs(client: &GithubClient, repo: &str, run_id: u64) -> Result<()> {
    let (resp, _) = client.fetch_jobs(repo, run_id).await?;
    let items: Vec<JobItem> = resp.jobs.iter().map(JobItem::from).collect();
    println!("{}", serde_json::to_string(&items)?);
    Ok(())
}
