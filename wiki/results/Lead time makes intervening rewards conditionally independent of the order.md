---
type: result
summary: In a lost-sales inventory system with deterministic lead time, the inventory and cost for the periods after an order until it arrives are conditionally independent of that order given the state at the order time.
kind: lemma
rigor: proved
provenance: published
source: "[[amiri2026delay]]"
locator: "Lemma 4.1"
assumes: ["[[Inventory demand is non-negative and identically distributed]]", "[[The policy is admissible and differentiable with zero-mean score]]"]
independent-of: [architecture, initialization, objective, regime]
uses: ["[[Delayed reinforcement]]"]
shows: []
quantity: []
models: []
architectures: []
review: draft
---

In a single-item periodic-review lost-sales inventory system with deterministic lead time $L_{\mathrm{lead}}$, for every period $u\ge1$ and every $k\in\{0,\dots,L_{\mathrm{lead}}-1\}$ the on-hand inventory $J_{u+k}$ is a measurable function $\Phi_k$ of the state $\Xi_u$ and the demands $D_u,\dots,D_{u+k-1}$ that does not depend on the order $A_u$ placed at period $u$. Consequently the holding and lost-sales cost $C_{u+k}$ is conditionally independent of $A_u$ given the state $\Xi_u$, and

$$\mathbb{E}[C_{u+k}\mid \Xi_u,A_u]=\mathbb{E}[C_{u+k}\mid \Xi_u],\qquad k=0,\dots,L_{\mathrm{lead}}-1.$$

The order does enter the inventory at period $u+L_{\mathrm{lead}}$, so the $L_{\mathrm{lead}}$ rewards $C_u,\dots,C_{u+L_{\mathrm{lead}}-1}$ are uninformative about the order in the conditional-mean sense; this is a concrete conditional-independence form of the delayed reinforcement of [[Delayed reinforcement]].

```quote
#### Lemma 4.1 (Delayed onset of influence)

For every $t\geq 1$ and every $k\in\{0,\dots,L-1\}$ there is a measurable map $\phi_{k}$, not depending on $A_{t}$, with $I_{t+k}=\phi_{k}(S_{t},D_{t},\dots,D_{t+k-1})$ almost surely. Consequently $R_{t+k}$ is conditionally independent of $A_{t}$ given $S_{t}$, and in particular

$$\mathbb{E}\bigl[R_{t+k}\mid S_{t},A_{t}\bigr]=\mathbb{E}\bigl[R_{t+k}\mid S_{t}\bigr],\qquad k=0,\dots,L-1.$$

(11)

Moreover $I_{t+L}=E_{t+L-1}+A_{t}$, so that $\partial^{\mathrm{d}}I_{t+L}/\partial A_{t}=1$.
```

> [!notation]
> - $L_{\mathrm{lead}}$ — the deterministic lead time of the inventory system; the source writes `L`.
> - $u$ — a review period; the source writes `t`.
> - $J_{u+k}$ — the on-hand inventory at period $u+k$; the source writes `I_{t+k}`.
> - $\Xi_u$ — the state of the inventory system at period $u$, including the pipeline of outstanding orders; the source writes `S_t`.
> - $D_u$ — the demand in period $u$.
> - $A_u$ — the order placed at period $u$.
> - $\Phi_k$ — the measurable map giving inventory at period $u+k$ from $\Xi_u$ and intervening demands; the source writes `\phi_k`.
> - $C_{u+k}$ — the holding and lost-sales cost at period $u+k$; the source writes `R_{t+k}`.

## Proof

The source proves the lemma directly from the inventory balance equations: an order placed at $u$ does not arrive until $u+L_{\mathrm{lead}}$, so the on-hand inventory before arrival is determined by the state and intervening demands alone, and the cost at those periods depends on the order only through the inventory ([[amiri2026delay]], Section 4.1.1).

## Remarks

- The lemma holds for any non-negative i.i.d. demands from an unknown continuous distribution, as the source assumes, and any admissible policy whose support respects the state-dependent capacity constraint; its conditional-independence conclusion uses the independence of demands across periods and of the policy randomization ([[amiri2026delay]], Section 3.1, Section 4.1.1 and Appendix B.1).
- Its proof does not imply that the order has no effect after period $u+L_{\mathrm{lead}}$; the order enters the inventory then, and the paper later defines the end of its direct influence window ([[amiri2026delay]], Section 4.1.2).
- The lemma gives conditional independence of the cost from the order given the state, and in particular equality of conditional means ([[amiri2026delay]], Lemma 4.1 and Appendix B.1).
