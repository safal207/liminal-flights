# Partner-route screen: review draft, not deployed

**Current verdict: DEMO_ONLY.** No partner checkout, live search, booking, or
commission is available. The first proposed scope is Gazipaşa (GZP) or Antalya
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
- If an actual live route is approved later: show a separate **Данные партнёра**
  state and identify the approved partner. Only then may a reviewed
  «Проверить цену и наличие у партнёра» handoff be rendered for the approved
  offer. Before the handoff, say that current price and availability are
  confirmed by the partner and explain any applicable relationship or terms.
  Never imply Liminal has received or confirmed an order based on a click.

## Future gate contract (not implemented)

The existing static site cannot unlock live operations. A future trusted backend
must resolve a server-side gate independently of the browser. The browser may
render the gate decision but may not override it via a URL, browser storage,
debug flag, or mock offer.

| Server-side prerequisite | Required for a live handoff |
| --- | --- |
| Evidence of written approval | In force; permits the exact surface, country-market and outbound handoff. Test-mode approval is not live approval. |
| Partner identity | Verified partner/program identifier bound to the approved integration. No production secrets or evidence internals in browser responses. |
| Route coverage | Exact approved origin and destination airport for this market. |
| Offer evidence | Real provider offer, still eligible and fresh per provider terms; not mocked, stale, or silently substituted. |
| Handoff and disclosure | Approved destination and handoff flow validated by the backend; applicable disclosure and any required consent satisfied. |

Any absent, unverified, mismatched, expired or revoked prerequisite means
`DEMO_ONLY`: no outbound CTA, URL, network request, or partner click event.
A future configuration records an internal evidence reference, explicit
environment, verified partner/program identity, approved origin–destination
airport pairs, permitted handoff and review owner. The draft intentionally
contains no partner identifiers, URLs, credentials or runtime configuration.

## Review checklist

| Given | Expected |
| --- | --- |
| No signed approval or no verified partner ID | Read demo copy; no outbound interaction |
| Only test-mode approval | No live CTA, even with synthetic confirmation |
| GZP→one approved Moscow airport; AYT or a different airport is not covered | Deny handoff for that unapproved exact route; do not broaden coverage |
| Partner access missing, offer stale, or consent required and absent | Fail closed; do not silently redirect |
| Browser parameter or storage claims live status | Ignore it; same server decision |
| Verified eligible live offer and all future checks pass | Handoff is eligible only after separately approved implementation; a click is not a booking |

Booking and commission reconciliation are independent of this screen and covered
by issue #15, not by this draft. See [Provider access](PROVIDER_ACCESS.md) and
[Conversion funnel](CONVERSION_FUNNEL.md).
