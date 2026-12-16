# Partner-route screen: review draft, not deployed

**Current verdict: DEMO_ONLY.** No affiliate referral, provider checkout, live search, booking,
or commission is available. The first proposed go-live is a route-level
referral through an approved Travelpayouts/Aviasales program. It is not a
live inventory integration or an individual quoted-offer handoff. The first proposed scope is Gazipaşa (GZP) or Antalya
(AYT) to one explicitly approved Moscow airport at a time. City-wide coverage,
including any other Moscow airport, is not assumed.

## Screen copy

Suggested placement: one dedicated view on the existing site, not another
fare card. Do not mount this draft on the public site.

- Title: **Газипаша или Анталья → Москва**
- Badge: **Демо**
- Explanation: «Цены, расписание и наличие мест в примерах вымышлены.
  Купить билет в Liminal Flights пока нельзя.»
- Primary action: «Посмотреть примеры маршрутов» (existing internal demo only).
- Status text, not a clickable or disabled booking control: «Переход к
  партнёру пока недоступен.»
- If the route-level referral is approved later: show a distinct **Переход к
  партнёру** section and identify the approved partner. Use «Посмотреть рейсы
  у партнёра». Show no price, fare, availability or savings claim; the
  partner displays these on its own site. Explain the affiliate relationship
  where required, before the click. Do not mix this CTA with an individual
  fictional fare or imply Liminal has received or confirmed an order.

## Future route-referral gate (not implemented)

The browser may render an approved referral decision but may not unlock it
via a URL, browser storage, debug flag, or mock offer. A future trusted
configuration, reviewed before publication, or server-side gate controls it.

| Prerequisite | Required for a route-level referral |
| --- | --- |
| Evidence of written approval | In force; permits the exact site/domain, market, route-link generation and promotion. Test-mode approval is not live approval. |
| Partner identity | Verified partner/program identifier bound to the approved integration. No production secrets or evidence internals in browser responses. |
| Route coverage | Exact approved origin and destination airport for this market. |
| Link and attribution | Use only the program-approved route-link generation method, the approved destination host, the assigned tracking identifier and allowed tracking parameters. |
| Disclosure and consent | Approved affiliate disclosure and any required consent. |

Any absent, unverified, mismatched, expired or revoked prerequisite means
`DEMO_ONLY`: no outbound CTA, URL, network request, or partner click event.
A future configuration records an internal evidence reference, explicit
environment, verified partner/program identity, approved origin–destination
airport pairs, allowed host/link generation, permitted tracking, disclosure,
and review owner. A fresh quote is not required for this route-only action.
A separate future individual-offer path would require approved inventory rights
and a fresh, verified matching quote from the provider. The draft intentionally
contains no partner identifiers, URLs, credentials or runtime configuration.

## Review checklist

| Given | Expected |
| --- | --- |
| No signed approval or no verified partner ID | Read demo copy; no outbound interaction |
| Only test-mode approval | No live CTA, even with synthetic confirmation |
| GZP→one approved Moscow airport; AYT or a different airport is not covered | Deny handoff for that unapproved exact route; do not broaden coverage |
| Partner access missing, unapproved link host or tracking, or required consent absent | Fail closed; do not silently redirect |
| Browser parameter or storage claims live status | Ignore it; same trusted gate decision |
| Approved route-only link and all referral checks pass | Referral is eligible only after implementation review; no local price, and a click is not a booking |

Booking and commission reconciliation are independent of this screen and covered
by issue #15, not by this draft. See [Provider access](PROVIDER_ACCESS.md) and
[Conversion funnel](CONVERSION_FUNNEL.md).
