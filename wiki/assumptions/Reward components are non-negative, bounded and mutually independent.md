---
type: assumption
summary: Reward components are non-negative, their total has a time-independent distribution on [0,1] and mean in [0,1], and their sequences are mutually independent.
axis: target
source: "[[mondal2023delayed]]"
locator: "Assumption 1"
about: ["[[Credit assignment with delayed rewards]]"]
review: draft
---

For every period and state-action pair, the reward components are non-negative, their total has a distribution on the interval from zero to one that does not depend on time and has mean in that interval, and the reward sequences are mutually independent across times and across state-action pairs.

```quote
#### Assumption 1

It is assumed that $\forall t\in\{1,2,\cdots\}$, $\forall(s,a)\in\mathcal{S}\times\mathcal{A}$, the following holds.

$\displaystyle(a)~||\boldsymbol{r}_{t}(s,a)||_{1}\sim D(s,a)\in\Delta[0,1],$

$\displaystyle(b)~\mathbb{E}||\boldsymbol{r}_{t}(s,a)||_{1}=r(s,a)\in[0,1],$

$\displaystyle(c)~\{\boldsymbol{r}_{t}(s,a)\}_{t\geq 1,(s,a)\in\mathcal{S}\times\mathcal{A}}\text{ are mutually independent},$

where $||\cdot||_{1}$ denotes the $1$-norm.

Assumption 1(a) dictates that the reward sequences generated from $(s,a)$ are such that the sum of their components can be thought of as samples taken from a certain distribution, $D(s,a)$, over $[0,1]$. Note that the distribution, $D(s,a)$, is independent of $t$. Assumption 1(b) explains that the expected value of the sum of the reward components generated from $(s,a)$ equals $r(s,a)\in[0,1]$. Finally, Assumption 1(c) clarifies that the reward sequences generated at different instances (either by the same or distinct state-action pairs) are presumed to be independent of each other.
```

## Remarks

- The source introduces the reward components as non-negative before stating Assumption 1 ([[mondal2023delayed]], Section 2).
- Together with [[Reward spillover is bounded by d]], this is the reward assumption used in [[Delayed reward adds an additive term to the regret of an average-reward MDP]].
