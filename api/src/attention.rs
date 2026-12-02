use chrono::{Days, NaiveDate};
use serde::Serialize;

pub const DUE_SOON_DAYS: u64 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MilestoneStatus {
    NotStarted,
    InProgress,
    Completed,
    OnHold,
    Blocked,
}

impl MilestoneStatus {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "not_started" => Self::NotStarted,
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "on_hold" => Self::OnHold,
            "blocked" => Self::Blocked,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionStatus {
    NotStarted,
    InProgress,
    Submitted,
    AwaitingResponse,
    Discharged,
    Blocked,
    NotApplicable,
}

impl ConditionStatus {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "not_started" => Self::NotStarted,
            "in_progress" => Self::InProgress,
            "submitted" => Self::Submitted,
            "awaiting_response" => Self::AwaitingResponse,
            "discharged" => Self::Discharged,
            "blocked" => Self::Blocked,
            "not_applicable" => Self::NotApplicable,
            _ => return None,
        })
    }

    pub fn is_outstanding(self) -> bool {
        !matches!(self, Self::Discharged | Self::NotApplicable)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttentionKind {
    OverdueMilestone,
    OverdueCondition,
    OverdueAction,
    Blocked,
    DueSoon,
    PreCommencement,
}

impl AttentionKind {
    pub fn rank(self) -> u8 {
        match self {
            Self::OverdueMilestone
            | Self::OverdueCondition
            | Self::OverdueAction
            | Self::Blocked => 0,
            Self::DueSoon | Self::PreCommencement => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MilestoneView {
    pub id: uuid::Uuid,
    pub project_id: uuid::Uuid,
    pub name: String,
    pub baseline_finish: Option<NaiveDate>,
    pub forecast_finish: Option<NaiveDate>,
    pub status: MilestoneStatus,
}

#[derive(Debug, Clone)]
pub struct ConditionView {
    pub id: uuid::Uuid,
    pub project_id: uuid::Uuid,
    pub title: String,
    pub reference: Option<String>,
    pub status: ConditionStatus,
    pub due_on: Option<NaiveDate>,
    pub trigger_kind: Option<String>,
    pub kind: String,
}

pub fn action_attention(
    status: &str,
    due_on: Option<NaiveDate>,
    today: NaiveDate,
) -> Option<AttentionKind> {
    let open = matches!(status, "open" | "in_progress" | "blocked");
    if !open {
        return None;
    }
    if due_on.is_some_and(|date| date < today) {
        return Some(AttentionKind::OverdueAction);
    }
    if status == "blocked" {
        return Some(AttentionKind::Blocked);
    }
    let horizon = today.checked_add_days(Days::new(DUE_SOON_DAYS))?;
    if due_on.is_some_and(|date| date <= horizon) {
        return Some(AttentionKind::DueSoon);
    }
    None
}

pub fn effective_finish(
    forecast_finish: Option<NaiveDate>,
    baseline_finish: Option<NaiveDate>,
) -> Option<NaiveDate> {
    forecast_finish.or(baseline_finish)
}

pub fn milestone_is_open(status: MilestoneStatus) -> bool {
    !matches!(status, MilestoneStatus::Completed | MilestoneStatus::OnHold)
}

pub fn milestone_attention(item: &MilestoneView, today: NaiveDate) -> Option<AttentionKind> {
    if item.status == MilestoneStatus::Blocked {
        return Some(AttentionKind::Blocked);
    }
    let finish = effective_finish(item.forecast_finish, item.baseline_finish)?;
    if !milestone_is_open(item.status) {
        return None;
    }
    if finish < today {
        return Some(AttentionKind::OverdueMilestone);
    }
    let horizon = today.checked_add_days(Days::new(DUE_SOON_DAYS))?;
    if finish <= horizon {
        return Some(AttentionKind::DueSoon);
    }
    None
}

pub fn condition_attention(item: &ConditionView, today: NaiveDate) -> Option<AttentionKind> {
    if item.status == ConditionStatus::Blocked {
        return Some(AttentionKind::Blocked);
    }
    if let Some(due_on) = item.due_on {
        if item.status.is_outstanding() && due_on < today {
            return Some(AttentionKind::OverdueCondition);
        }
        if item.status.is_outstanding() {
            if let Some(horizon) = today.checked_add_days(Days::new(DUE_SOON_DAYS)) {
                if due_on <= horizon {
                    return Some(AttentionKind::DueSoon);
                }
            }
        }
    }
    if item.trigger_kind.as_deref() == Some("pre_commencement") && item.status.is_outstanding() {
        return Some(AttentionKind::PreCommencement);
    }
    None
}

pub fn next_milestone(items: &[MilestoneView], project_id: uuid::Uuid) -> Option<&MilestoneView> {
    items
        .iter()
        .filter(|item| item.project_id == project_id && milestone_is_open(item.status))
        .min_by_key(|item| {
            (
                effective_finish(item.forecast_finish, item.baseline_finish)
                    .unwrap_or(NaiveDate::MAX),
                item.name.clone(),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn day(value: &str) -> NaiveDate {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
    }

    fn milestone(
        status: MilestoneStatus,
        baseline: Option<&str>,
        forecast: Option<&str>,
    ) -> MilestoneView {
        MilestoneView {
            id: uuid::Uuid::nil(),
            project_id: uuid::Uuid::nil(),
            name: "Stage 3".into(),
            baseline_finish: baseline.map(day),
            forecast_finish: forecast.map(day),
            status,
        }
    }

    #[test]
    fn forecast_replaces_baseline_for_lateness() {
        let today = day("2026-06-15");
        let late = milestone(
            MilestoneStatus::InProgress,
            Some("2026-06-01"),
            Some("2026-06-20"),
        );
        assert_eq!(
            milestone_attention(&late, today),
            Some(AttentionKind::DueSoon)
        );

        let overdue = milestone(MilestoneStatus::NotStarted, Some("2026-06-01"), None);
        assert_eq!(
            milestone_attention(&overdue, today),
            Some(AttentionKind::OverdueMilestone)
        );
    }

    #[test]
    fn completed_and_on_hold_milestones_are_not_late() {
        let today = day("2026-06-15");
        for status in [MilestoneStatus::Completed, MilestoneStatus::OnHold] {
            let item = milestone(status, Some("2026-06-01"), None);
            assert_eq!(milestone_attention(&item, today), None);
        }
    }

    #[test]
    fn blocked_milestone_is_attention_without_a_date() {
        let item = milestone(MilestoneStatus::Blocked, None, None);
        assert_eq!(
            milestone_attention(&item, day("2026-06-15")),
            Some(AttentionKind::Blocked)
        );
    }

    #[test]
    fn conditions_without_a_due_date_are_not_overdue() {
        let item = ConditionView {
            id: uuid::Uuid::nil(),
            project_id: uuid::Uuid::nil(),
            title: "Materials".into(),
            reference: None,
            status: ConditionStatus::InProgress,
            due_on: None,
            trigger_kind: None,
            kind: "planning".into(),
        };
        assert_eq!(condition_attention(&item, day("2026-06-15")), None);
    }

    #[test]
    fn discharged_conditions_drop_out_of_the_queue() {
        let item = ConditionView {
            id: uuid::Uuid::nil(),
            project_id: uuid::Uuid::nil(),
            title: "Drainage".into(),
            reference: Some("4".into()),
            status: ConditionStatus::Discharged,
            due_on: Some(day("2026-01-01")),
            trigger_kind: Some("pre_commencement".into()),
            kind: "planning".into(),
        };
        assert_eq!(condition_attention(&item, day("2026-06-15")), None);
        assert!(!item.status.is_outstanding());
    }

    #[test]
    fn pre_commencement_conditions_stay_in_the_queue_without_a_date() {
        let item = ConditionView {
            id: uuid::Uuid::nil(),
            project_id: uuid::Uuid::nil(),
            title: "CEMP".into(),
            reference: None,
            status: ConditionStatus::NotStarted,
            due_on: None,
            trigger_kind: Some("pre_commencement".into()),
            kind: "planning".into(),
        };
        assert_eq!(
            condition_attention(&item, day("2026-06-15")),
            Some(AttentionKind::PreCommencement)
        );
    }

    #[test]
    fn overdue_actions_come_before_a_blocked_action_with_no_date() {
        let today = day("2026-06-15");
        assert_eq!(
            action_attention("open", Some(day("2026-06-01")), today),
            Some(AttentionKind::OverdueAction)
        );
        assert_eq!(
            action_attention("blocked", None, today),
            Some(AttentionKind::Blocked)
        );
        assert_eq!(
            action_attention("open", Some(day("2026-06-20")), today),
            Some(AttentionKind::DueSoon)
        );
        assert_eq!(
            action_attention("done", Some(day("2026-06-01")), today),
            None
        );
    }

    #[test]
    fn not_applicable_is_excluded_from_outstanding() {
        assert!(!ConditionStatus::NotApplicable.is_outstanding());
        assert!(ConditionStatus::AwaitingResponse.is_outstanding());
    }
}
