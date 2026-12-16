---
type: result
summary: "Under pushforward concentrability, the batch value-function tournament returns a near-optimal policy with polynomial sample complexity, with error controlled by the value class's approximation error."
rigor: proved
kind: theorem
provenance: published
source: "[[xie2021batch]]"
locator: "Theorem 2"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Pushforward concentrability]]", "[[Batch value-function tournament]]"]
independent-of: [initialization, objective, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let a finite [[Discounted Markov decision process]] have a finite value-function class $\mathcal{F}$ with approximation error

$$\Delta_{\mathcal{F}}=\inf_{f\in\mathcal{F}}\lVert f-Q^\star\rVert_\infty,$$

and let a batch $D$ of $n$ transitions satisfy [[Independent batch of transitions]] with a data distribution $\mu$ satisfying [[Pushforward concentrability]] with coefficient $C$. Then with probability at least $1-\delta$, [[Batch value-function tournament]] with discretization $\varepsilon_{\mathrm{dct}}=((1-\gamma)^2\varepsilon V_{\max})/(16\sqrt{C})$ returns a policy $\hat g$ satisfying

$$J(g^\star)-J(\hat g)\leq\frac{(4+8\sqrt{C})\Delta_{\mathcal{F}}}{(1-\gamma)^2}+\varepsilon V_{\max}$$

when

$$n=\tilde O\!\left(\frac{C^2\log(\lvert\mathcal{F}\rvert/\delta)}{\varepsilon^4(1-\gamma)^8}\right).$$

```quote
#### Theorem 2 .

Under Assumption 1, with probability at least $1-\delta$, BVFT (Algorithm 1) with $\epsilon_{\text{dct}}=\frac{(1-\gamma)^{2}\epsilon V_{\max}}{16\sqrt{C}}$ returns a policy $\hat{\pi}$ that satisfies

$\displaystyle J(\pi^{\star})-J(\hat{\pi})\leq\frac{(4+8\sqrt{C})\epsilon_{\mathcal{F}}}{(1-\gamma)^{2}}+\epsilon\cdot V_{\max},$

(1)
[...]
$\displaystyle |D|=\tilde{O}\left(\frac{C^{2}\ln\frac{|\mathcal{F}|}{\delta}}{\epsilon^{4}(1-\gamma)^{8}}\right).$
```

> [!notation]
> - $\Delta_{\mathcal{F}}$ — the realizability error: the smallest $\ell_\infty$ distance of a function in $\mathcal{F}$ to $Q^\star$.
> - $\varepsilon_{\mathrm{dct}}$ — the discretization resolution of the tournament.
> - $J(g)$ — the expected discounted return of policy $g$ from the initial state distribution.
> - $\hat g$ — the greedy policy of the function returned by the tournament.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\delta$ — the failure probability, in the open interval from zero to one.

## Proof

The source proves Theorem 2 in Section 6 from Proposition 5, which analyzes the pairwise comparison on a piecewise-constant class, and Lemma 11, which bounds the number of groups by $(V_{\max}/\varepsilon_{\mathrm{dct}})^2$. It applies the pairwise guarantee to every comparison involving the best function in $\mathcal{F}$, takes a union bound over the $2\lvert\mathcal{F}\rvert$ such pairs, and converts the $\ell_2$ error of the returned function into a suboptimality bound.

## Remarks

- This result does not prove, support or refute [[Value profiles plus realizability do not give polynomial sample complexity]]: it gives a positive result under exact realizability (the case $\Delta_{\mathcal{F}}=0$), which speaks against the conjecture's picture, but it assumes [[Pushforward concentrability]] on the data, which is stronger than the [[Full concentratability]] used in the conjecture. The source says that the original hardness conjecture remains unsolved and that its construction fails under the weaker data condition; [[foster2022barriers]] later proves the conjecture with full concentratability.
- Theorem 2 assumes only Assumption 1 and allows any finite class; its bound has a term linear in the approximation error $\Delta_{\mathcal{F}}$ plus the discretization term $\varepsilon V_{\max}$, so exact realizability is the special case $\Delta_{\mathcal{F}}=0$. It depends on $\log\lvert\mathcal{F}\rvert$ only, not on the size of the state space.
- The sample complexity has a fourth-power dependence on the inverse suboptimality tolerance; the source attributes this to the $O(1/\varepsilon^2)$ complexity of the piecewise-constant classes created in each pairwise comparison and the statistical rate.
- The source's Section 7.2 shows that the guarantee fails under mere full concentratability: a contrived data distribution with missing data at an unreachable state gives the projected Bellman operator more than one fixed point and can make BVFT output a suboptimal policy even with infinite data.
