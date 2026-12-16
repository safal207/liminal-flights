//! Issue #15: test-only contract sketch, not an adapter or authorization mechanism.
//! All IDs, routes and approvals below are synthetic. No external I/O or revenue.

use std::collections::BTreeSet;

const APPROVED_FIXTURE_FEED: &str = "approved-test-feed";
type Route = (&'static str, &'static str);

#[derive(Clone, Copy)]
struct Click {
    id: &'static str,
    provider: &'static str,
    route: Route,
}

#[derive(Clone, Copy)]
struct BookingFixture {
    feed: &'static str,
    provider: &'static str,
    event_id: &'static str,
    booking_id: &'static str,
    click_id: &'static str,
    route: Route,
    confirmed: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Commission {
    NotAsserted,
}

#[derive(Debug, PartialEq, Eq)]
struct Evidence {
    click_observed: bool,
    confirmed_sandbox_bookings: usize,
    commission: Commission,
}

/// This only replays static fixtures. A future adapter must derive feed provenance
/// from verified server-side credentials/signatures, never a caller's string.
fn replay(click: Click, fixtures: &[BookingFixture]) -> Evidence {
    let mut event_ids = BTreeSet::new();
    let mut booking_ids = BTreeSet::new();
    for fixture in fixtures {
        if fixture.feed == APPROVED_FIXTURE_FEED
            && fixture.provider == click.provider
            && fixture.click_id == click.id
            && fixture.route == click.route
            && fixture.confirmed
            && !fixture.event_id.is_empty()
            && !fixture.booking_id.is_empty()
            && event_ids.insert(fixture.event_id)
        {
            booking_ids.insert(fixture.booking_id);
        }
    }
    Evidence {
        click_observed: true,
        confirmed_sandbox_bookings: booking_ids.len(),
        commission: Commission::NotAsserted,
    }
}

fn click_and_event(route: Route) -> (Click, BookingFixture) {
    let click = Click {
        id: "synthetic-click",
        provider: "fictional-provider",
        route,
    };
    let fixture = BookingFixture {
        feed: APPROVED_FIXTURE_FEED,
        provider: click.provider,
        event_id: "synthetic-event",
        booking_id: "synthetic-booking",
        click_id: click.id,
        route,
        confirmed: true,
    };
    (click, fixture)
}

#[test]
fn click_alone_is_not_booking_or_commission() {
    let (click, _) = click_and_event(("GZP", "VKO"));
    assert_eq!(
        replay(click, &[]),
        Evidence {
            click_observed: true,
            confirmed_sandbox_bookings: 0,
            commission: Commission::NotAsserted,
        }
    );
}

#[test]
fn only_matching_confirmed_events_from_the_approved_fixture_feed_count() {
    for route in [("GZP", "VKO"), ("AYT", "SVO")] {
        let (click, event) = click_and_event(route);
        let unrelated = [
            BookingFixture {
                feed: "unapproved-feed",
                ..event
            },
            BookingFixture {
                provider: "other-provider",
                ..event
            },
            BookingFixture {
                click_id: "other-click",
                ..event
            },
            BookingFixture {
                route: (route.0,
                "LED"),
                ..event
            },
            BookingFixture {
                confirmed: false,
                ..event
            },
            BookingFixture {
                booking_id: "",
                ..event
            },
            BookingFixture {
                event_id: "",
                ..event
            },
        ];
        assert_eq!(replay(click, &unrelated).confirmed_sandbox_bookings, 0);
        let mut fixtures = unrelated.to_vec();
        fixtures.push(event);
        fixtures.push(event);
        fixtures.push(BookingFixture {
            event_id: "redelivery-new-id",
            ..event
        });
        fixtures.push(BookingFixture {
            booking_id: "duplicate-event-other-booking",
            ..event
        });
        assert_eq!(
            replay(click, &fixtures),
            Evidence {
                click_observed: true,
                confirmed_sandbox_bookings: 1,
                commission: Commission::NotAsserted,
            }
        );
    }
}
