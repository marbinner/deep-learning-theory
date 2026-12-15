---
type: definition
kind: quantity
summary: The first integer update at which population risk has fallen by a prescribed amount from its initial value.
uses: ["[[Population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

For a discrete trajectory $\theta_t$ and a positive level $r$, let

$$\Delta_t=R(\theta_0)-R(\theta_t),\qquad
\tau(r)=\inf\{t\ge1:\Delta_t\ge r\},$$

where $R(\theta)$ is the [[Population risk|population risk]] at parameters $\theta$. The infimum runs over integers and is infinite if the set is empty.

> [!notation]
> - $\Delta_t$ — decrease in population risk from the start to update $t$.
> - $r$, $\tau$ — specified risk decrease and its first passage time in updates.

## Remarks

A first passage makes no assertion about later updates. Training loss and population risk can move in different directions.
