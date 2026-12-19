---
type: result
summary: Under the shared-minimizer condition the ideal continual learner solves every task optimally, its feasible set after task t being exactly the intersection of the minimizer sets of the first t tasks.
rigor: proved
kind: proposition
provenance: published
source: "[[peng2023ideal]]"
locator: "Proposition 1, Section 2.3; proof in Appendix H"
assumes: ["[[All tasks share a global minimizer]]", "[[Ideal Continual Learner]]", "[[Each task fitted exactly inside the feasible set of the previous tasks]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Continual learning theory]]"]
review: draft
---

Let the tasks be $1,\dots,T$ with global minimizer sets $\mathcal{G}_t$ of their objectives over the hypothesis space $\mathcal{W}$, and suppose [[All tasks share a global minimizer|all tasks share a common global minimizer]]. Run the [[Ideal Continual Learner]]. Then for every $t=1,\dots,T$ its feasible set after task $t$ is exactly the intersection of the first $t$ tasks' minimizer sets,

$$\mathcal{K}_t=\bigcap_{t'=1}^{t}\mathcal{G}_{t'},$$

where the source writes its index $i$ for the tasks.

so the learner solves every task optimally: it never forgets, by design. The result holds for each task of the sequence in the paper's setup — a fixed shared hypothesis space $\mathcal{W}\subset\mathbb{R}^n$ and given datasets, with the generalization to per-task hypothesis spaces set aside ([[peng2023ideal]], Section 2.1) — whatever the data and the losses are, as long as the common minimizer exists.

```quote
#### Proposition 1 (Sufficiency) .

Under Assumption 1, $\ICL^{\dagger}$ solves all tasks optimally. In other words, we have $\mathcal{K}_{t}=\cap_{i=1}^{t}\mathcal{G}_{i}$ for every $t=1,\dots,T$.
```

## Proof

The proof is in the source's Section 2.3. By induction on $t$: the recursion of the ideal learner restricts the feasible set to the minimizers of task $t$ inside the feasible set of the previous tasks, so $\mathcal{K}_t=\mathcal{K}_{t-1}\cap\mathcal{G}_t$; under the shared-minimizer condition the intersection $\bigcap_{t'=1}^{t}\mathcal{G}_{t'}$ is nonempty, so the restriction never empties the feasible set, and it equals the intersection of the first $t$ tasks' minimizer sets.

## Remarks

- The source pairs this sufficiency with a minimality argument (Section 2.3): a learner whose stored information does not reveal every common minimizer may conclude that no common minimizer exists, or forget; preventing forgetting then requires storing the whole set $\mathcal{K}_t$ or its equivalent information.
- "Optimally" here is on the given datasets: the feasible set is the intersection of the empirical minimizer sets. The population version of the claim needs the source's Assumption 2, [[Tasks have a shared population minimizer]], and its generalization bounds (Section 4).
