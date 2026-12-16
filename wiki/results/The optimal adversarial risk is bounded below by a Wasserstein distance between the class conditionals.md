---
type: result
summary: On a balanced binary task with 0-1 loss, the optimal adversarial risk is at least one half of one minus the s-Wasserstein distance between the class conditionals divided by twice the radius, raised to s.
rigor: proved
kind: corollary
provenance: published
source: "[[pydi2020adversarial]]"
locator: "Corollary 3.1, Section 3"
assumes: ["[[Balanced binary classification on a metric space]]", "[[Zero-one loss]]"]
uses: ["[[Robust classification error]]", "[[Adversarial transport cost between class conditionals]]"]
independent-of: [algorithm, architecture, initialization, regime]
quantity: ["[[Robust classification error]]"]
review: draft
---

Let the task be a [[Balanced binary classification on a metric space|balanced binary classification task]] on a metric space with class-conditional distributions $p_0,p_1$ and let the loss be the [[Zero-one loss|0--1 loss]]. For a perturbation radius $\varepsilon>0$ and an order $s\ge1$, let $\mathcal{W}_s(p_0,p_1)$ be the $s$-Wasserstein distance between $p_0$ and $p_1$. Then the least [[Robust classification error|robust classification error]] $R_\varepsilon^\star$ over binary classifiers that are indicators of topologically closed subsets of the metric space satisfies

$$R_\varepsilon^\star\ge\frac{1}{2}\left[1-\left(\frac{\mathcal{W}_s(p_0,p_1)}{2\varepsilon}\right)^s\right].$$

> [!notation]
> - $\varepsilon$ — the perturbation radius.
> - $s$ — the order of the Wasserstein distance, at least one; the source writes it $p$.
> - $\mathcal{W}_s(p_0,p_1)$ — the $s$-Wasserstein distance between the class-conditional distributions $p_0$ and $p_1$.
> - $R_\varepsilon^\star$ — the least robust classification error, that is, the optimal adversarial risk, over measurable classifiers.
> - $p_0$ — the class-conditional distribution of the inputs carrying the negative label.
> - $p_1$ — the class-conditional distribution of the inputs carrying the positive label.

```quote
#### Corollary 3.1 .

Under the setup considered in Theorem 2, we have the following bound for $p\geq 1$:

$\displaystyle R^{*}_{\epsilon}\geq\frac{1}{2}\left[1-\left(\frac{{W_{p}}(p_{0},p_{1})}{2\epsilon}\right)^{p}\right].$

(17)
```

## Proof

In the source, Section 3.1, proof of Corollary 3.1. The exact characterization of the optimal risk is the adversarial transport cost $T_N$, the least probability that a coupled pair of class-conditionals is at distance more than $2\varepsilon$ for the metric ball. By Markov's inequality the indicator of that event is at most the normalized distance between the coupled points to the power $s$, and taking the infimum over couplings gives the $s$-Wasserstein distance; the factor $1/2$ comes from the equal class priors.

## Remarks

- The source writes the order as `p`, the radius as `\epsilon` and the optimal risk as `R_\epsilon^\star`; this note writes $s$, $\varepsilon$ and $R_\varepsilon^\star$, because $p$ is the parameter count of the wiki.
- The bound depends on the class conditionals only through a Wasserstein distance. It is non-trivial only when $\mathcal{W}_s(p_0,p_1)<2\varepsilon$; when the distance is at least $2\varepsilon$, the right-hand side is at most zero and the exact transport characterization gives no bound from this inequality alone. The exact characterization is [[The optimal robust error of a balanced binary task is half one minus its adversarial transport cost|the transport identity]] (see also [[pydi2020adversarial]], Theorem 2).
- The source states Theorem 2 and Corollary 3.1 for binary classifiers that are indicators of topologically closed sets. In its comparison with the measurable-set formulation of [[bhagoji2019lower]], Section 3.1 of the source shows that the supremum over measurable sets equals the supremum over closed sets, so the bound also holds over all measurable classifiers.
- The source notes that these Wasserstein bounds are often loose in practice, which motivates computing the transport cost directly ([[pydi2020adversarial]], Section 4).
