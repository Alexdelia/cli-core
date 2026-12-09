use crate::Budget as _;
use crate::test_support::SemaphoreBudget;

#[tokio::test]
async fn default_acquire_at_least_grants_the_minimum_whatever_the_share() {
	let budget = SemaphoreBudget::new(10);
	let grant = budget.acquire_at_least(3, &u32::default).await.unwrap();
	assert_eq!(grant.held(), 3);
	assert_eq!(budget.available(), 7);
}
