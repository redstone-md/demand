# Budgets, billing and partners

Budgets exist in both editions. Billing and partners are SaaS only and live in
the `saas` crate.

## Budgets

Most cloud APIs do not expose the remaining credit balance, so Demand tracks
spend itself: running hours × the offer's hourly price, plus storage.

| Setting | Effect |
|---|---|
| Monthly limit | all servers using the budget stop and stay archived until the next period |
| Warning thresholds | notification at 50 %, 80 % and 100 % by default |
| Credit amount and expiry | the UI shows the projected date the credits run out at the current pace |

The estimate is shown next to the provider's own billing figures where the
provider has a billing API, so drift is visible.

## Billing (SaaS)

- Organisations hold a prepaid balance in their currency.
- Payment providers: Stripe and YooKassa, following the volt.rs `store`
  template.
- Plans add SaaS features; capacity rented through Demand is charged per
  started minute from the balance.
- A server on rented capacity stops when the balance reaches zero; its data
  stays in storage.

## Rented capacity through turtle.ac

Demand rents turtle.ac VPS monthly, runs `demand-agent` on them and sells the
capacity per hour. turtle.ac locations: Germany, Poland, Canada, Netherlands,
Estonia and Finland.

- Nodes form a pool per location. The scheduler packs servers onto nodes by
  memory, the largest sum that may run at once.
- Game traffic goes through Demand's edge behind TurtleGuard protection.
- If turtle.ac exposes an API for creating VPS, the pool grows and shrinks
  through a `ComputeProvider` adapter; until then nodes are added by hand.

## Partners

A partner is a host that adds its own machines to the rented pool:

1. The partner enrols machines with the agent and sets an hourly price per
   offer.
2. Demand sells the capacity, takes a commission and pays the partner
   monthly.
3. Partner machines get a reliability score from uptime and failed starts;
   the scheduler prefers higher scores at equal price.

turtle.ac is the first partner.
