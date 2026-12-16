---
type: result
summary: On a balanced binary task with 0-1 loss and bounded-support class conditionals, the optimal adversarial risk is one half if and only if the infinity-Wasserstein distance is at most twice the radius.
rigor: proved
kind: theorem
provenance: published
source: "[[pydi2020adversarial]]"
locator: "Theorem 3, Section 3"
assumes: ["[[Balanced binary classification on a metric space]]", "[[Zero-one loss]]"]
uses: ["[[Robust classification error]]", "[[Adversarial transport cost between class conditionals]]"]
independent-of: [algorithm, architecture, initialization, regime]
quantity: ["[[Robust classification error]]"]
review: draft
---

Let the task be a [[Balanced binary classification on a metric space|balanced binary classification task]] on a metric space with distance $\rho$ and bounded-support class-conditional distributions $p_0,p_1$, with the [[Zero-one loss|0--1 loss]] and perturbation radius $\varepsilon>0$. Let $D_\varepsilon(p_0,p_1)$ be the transport cost of [[pydi2020adversarial|Pydi and Jog]] ([[Adversarial transport cost between class conditionals]], Definition 1),

$$D_\varepsilon(p_0,p_1)=\inf_{\omega\in\Pi(p_0,p_1)}\mathbb{E}_{(x,x')\sim\omega}\mathbf{1}\{\rho(x,x')>2\varepsilon\}.$$

Then $D_\varepsilon(p_0,p_1)$ is zero if and only if the infinity-Wasserstein distance satisfies

$$W_\infty(p_0,p_1)\le2\varepsilon.$$

Consequently, the optimal adversarial risk, the least [[Robust classification error|robust classification error]] over binary classifiers that are indicators of topologically closed subsets of the metric space, equals $1/2$ exactly when this inequality holds.

> [!notation]
> - $\varepsilon$ — the perturbation radius.
> - $p_0$ — the class-conditional distribution of the inputs carrying the negative label.
> - $p_1$ — the class-conditional distribution of the inputs carrying the positive label.
> - $W_\infty(p_0,p_1)$ — the infinity-Wasserstein distance between $p_0$ and $p_1$.
> - $D_\varepsilon(p_0,p_1)$ — the transport cost of Pydi and Jog between $p_0$ and $p_1$.
> - $\rho$ — the distance on $\mathcal{X}$.
> - $\omega$ — a coupling of $p_0$ and $p_1$.
> - $\Pi(p_0,p_1)$ — the set of couplings of $p_0$ and $p_1$.

```quote
Our next result identifies a necessary and sufficient condition for $D_{\epsilon}(\mu,\nu)=0$ for probability measures on a bounded support. When this holds, adversarial risk is $1/2$; i.e., no classifier can do better than random choice.

#### Theorem 3 .

Let $\mu,\nu\in{\cal P}({\cal X})$. Then $D_{\epsilon}(\mu,\nu)=0$ if and only if $W_{\infty}(\mu,\nu)\leq 2\epsilon$.
```

## Proof

In the source, Section 3.1, proof of Theorem 3. If $W_\infty(p_0,p_1)\le2\varepsilon$, every closed set satisfies the expansion inequality of the source, so the Strassen dual expression for the transport cost $D_\varepsilon$ is at most zero and hence zero. Conversely, if $D_\varepsilon(p_0,p_1)=0$, a sequence of couplings with expected cost tending to zero is tight on bounded support and has a weakly convergent subsequence whose limit has all its mass within distance $2\varepsilon$, giving the infinity-Wasserstein bound. The value $1/2$ follows from the transport identity of Theorem 2.

## Remarks

- The source writes the class-conditional distributions as mu and nu, the radius as epsilon and the transport cost as D_epsilon; this note writes $p_0$, $p_1$, $\varepsilon$ and $D_\varepsilon$.
- The source states Theorem 3 for its cost $D_\varepsilon$, which charges one when $\rho(x,x')>2\varepsilon$. For closed metric balls in a geodesic metric space this cost equals the disjoint-neighborhood cost $T_N$ of [[bhagoji2019lower]]; in a general metric space the two can differ ([[Adversarial transport cost between class conditionals]]).
- This is the endpoint of the accuracy-robustness trade-off in geometric form: when the two class conditionals are within infinity-Wasserstein distance $2\varepsilon$, every pair of classes can be matched within distance $2\varepsilon$ and no classifier beats random guessing for the adversary. Conversely, a positive optimal robust accuracy is possible whenever the distance exceeds $2\varepsilon$, though the transport characterization is needed to know how much.
- The source states Theorem 2 for binary classifiers that are indicators of topologically closed sets, and Theorem 3 is stated for measures on a bounded support in that setup. In its comparison with the measurable-set formulation of [[bhagoji2019lower]], Section 3.1 of the source shows that the supremum over measurable sets equals the supremum over closed sets, so the conclusion also holds over all measurable classifiers.
- The assumption of bounded support is the one the source states before the theorem; the proof uses tightness of couplings on bounded support.
