---
type: assumption
summary: "The data distribution covers every state and action, and every one-step transition and the initial state are bounded by a constant times the state marginal of the data."
axis: data
source: "[[xie2021batch]]"
locator: "Assumption 1"
uses: ["[[Discounted Markov decision process]]"]
implies: ["[[Full concentratability]]"]
review: draft
---

A batch data distribution $\mu$ over $\mathcal{S}\times\mathcal{A}$ satisfies **pushforward concentrability** for a [[Discounted Markov decision process]] when $\mu(s,a)>0$ for every state-action pair $(s,a)$ and there are constants $C_{\mathcal{A}},C_{\mathcal{S}}\geq1$ such that

$$\mu(a\mid s)\geq\frac{1}{C_{\mathcal{A}}},\qquad \frac{P(s'\mid s,a)}{\mu(s')}\leq C_{\mathcal{S}},\qquad \frac{\mu_0(s)}{\mu(s)}\leq C_{\mathcal{S}}$$

for all $s\in\mathcal{S}$, $a\in\mathcal{A}$ and $s'\in\mathcal{S}$. The coefficient is $C=C_{\mathcal{S}}C_{\mathcal{A}}$.

```quote
#### Assumption 1 .

We assume that $\mu(s,a)>0~\forall s,a$. We further assume that

(1) There exists constant $1\leq C_{\mathcal{A}}<\infty$ such that for any $s\in\mathcal{S},a\in\mathcal{A}$, $\mu(a|s)\geq 1/C_{\mathcal{A}}$.

(2) There exists constant $1\leq C_{\mathcal{S}}<\infty$ such that for any $s\in\mathcal{S},a\in\mathcal{A},s^{\prime}\in\mathcal{S}$, $P(s^{\prime}|s,a)/\mu(s^{\prime})\leq C_{\mathcal{S}}$. Also $d_{0}(s)/\mu(s)\leq C_{\mathcal{S}}$.

It will be convenient to define $C=C_{\mathcal{S}}C_{\mathcal{A}}$.
```

> [!notation]
> - $\mu$ — the data distribution over state-action pairs.
> - $C$ — the pushforward concentrability coefficient `C=C_{\mathcal{S}}C_{\mathcal{A}}`, whose factors $C_{\mathcal{A}}$ and $C_{\mathcal{S}}$ bound the inverse action probability and the transition-to-state-marginal ratio respectively.

## Remarks

- The source writes the initial distribution as `d_0`; this note writes $\mu_0$, the symbol of [[Discounted Markov decision process]].
- Pushforward concentrability is stronger than [[Full concentratability]], as [[xie2021batch]] proves: it bounds the one-step transition kernel and the initial distribution by the data marginal, not only state-action distributions reachable by a policy. The source constructs an example where BVFT can fail under full concentratability alone.
