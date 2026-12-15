---
type: definition
kind: procedure
summary: "An offline value-function algorithm that repeatedly regresses a class member onto the empirical Bellman backup of the previous iterate."
axis: [algorithm, objective]
source: "[[chen2019information]]"
locator: "Section 2.2, Equation (2)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Fitted Q-iteration** (FQI) is an offline value-function algorithm for a [[Discounted Markov decision process]] that operates on a batch $D$ of transitions and a value-function class $\mathcal{F}$. It starts from an arbitrary $f_0\in\mathcal{F}$ and, at iteration $k$, sets

$$f_k=\arg\min_{f\in\mathcal{F}}\frac{1}{\lvert D\rvert}\sum_{(s,a,r,s')\in D}\Bigl(f(s,a)-r-\gamma\max_{a'}f_{k-1}(s',a')\Bigr)^2 .$$

The algorithm outputs the greedy policy of the final iterate $f_k$, namely the policy that chooses $\arg\max_a f_k(s,a)$ at each state.

```quote
The algorithm initializes $f_{0}\in\mathcal{F}$ arbitrarily, and iteratively computes $f_{k}$ as follows: in iteration $k$, the algorithm converts the dataset $D$ into a regression dataset, with $(s,a)$ being the input and $r+\gamma V_{f_{k-1}}(s^{\prime})$ as the output. It then minimizes the squared loss regression objective over $\mathcal{F}$, and the minimizer becomes $f_{k}$. More formally, $f_{k}:=\widehat{\mathcal{T}}_{\mathcal{F}}f_{k-1}$, where

$\displaystyle\widehat{\mathcal{T}}_{\mathcal{F}}f^{\prime}:=$
$\displaystyle~\argmin_{f\in\mathcal{F}}\mathcal{L}_{D}(f;f^{\prime})$

(2)

$\displaystyle\mathcal{L}_{D}(f;f^{\prime}):=$
$\displaystyle~\frac{1}{|D|}\sum_{(s,a,r,s^{\prime})\in D}\left(f(s,a)-r-\gamma V_{f^{\prime}}(s^{\prime})\right)^{2}.$
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $a'$ — an action at the next state `s'`.
## Remarks

- The source writes the greedy next-state value as $V_{f}(s')$; this note writes the maximum over actions explicitly.
- The source notes that FQI can oscillate and need not have a fixed point; its finite-sample guarantees hold for the greedy policy of an iterate even when the sequence does not converge, under completeness and coverage.