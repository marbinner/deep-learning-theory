---
type: definition
kind: procedure
summary: "An offline value-based procedure that compares every pair of candidate action-value functions through a piecewise-constant projected Bellman residual and returns the survivor."
source: "[[xie2021batch]]"
locator: "Algorithm 1"
uses: ["[[Discounted Markov decision process]]"]
axis: algorithm
review: draft
---

The **batch value-function tournament** (BVFT) takes a batch $D$ of transitions, a finite value-function class $\mathcal{F}$ and a discretization parameter $\varepsilon_{\mathrm{dct}}$. It discretizes the output of each candidate $q\in\mathcal{F}$ to $\bar q$, and for each ordered pair $q,q'\in\mathcal{F}$ defines the partition $\psi$ that groups state-action pairs with equal $(\bar q,\bar q')$; it computes the sample-based projected Bellman update $\widehat{\mathcal{T}}_\psi q$, the minimizer over functions constant on $\psi$ of the empirical squared error against $r+\gamma\max_{a'}q(s',a')$, and sets $\mathcal{E}(q;q')=\lVert q-\widehat{\mathcal{T}}_\psi q\rVert_{2,D}$. It then returns the greedy policy of

$$\hat q=\arg\min_{q\in\mathcal{F}}\max_{q'\in\mathcal{F}}\mathcal{E}(q;q').$$

```quote
To turn this idea into a polynomial algorithm, we note that the statistical complexity of the superset is affordable when $|\mathcal{F}|$ is constant, say, $|\mathcal{F}|=2$. This provides us with a procedure that identifies $Q^{\star}$ out of two candidate functions. To handle an exponentially large $\mathcal{F}$, we simply perform pairwise comparisons between all pairs of $f,f^{\prime}\in\mathcal{F}$, and output the function that has survived all pairwise comparisons involving it.
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $\varepsilon_{\mathrm{dct}}$ — the resolution at which the outputs of candidate functions are discretized.
> - $q$ — a candidate action-value function in $\mathcal{F}$.
> - $\bar q$ — the discretized output of $q$.
> - $\psi$ — the partition of state-action pairs induced by a pair of discretized candidate functions.
> - $\widehat{\mathcal{T}}_\psi$ — the sample-based projected Bellman update associated with $\psi$.
> - $\mathcal{E}(q;q')$ — the pairwise score of $q$ against $q'$.

## Remarks

- The source writes the projected Bellman update as `\widehat{\mathcal{T}}_{\phi}^{\mu}`; this note omits the superscript, as the update in Equation (3) already uses the batch distribution.
- The procedure enumerates all pairs in $\mathcal{F}$, so its running time is quadratic in the size of the class; it is used information-theoretically and for classes of polynomial cardinality.
- The projected Bellman update and the partition are those of Algorithm 1 and Definition 2 of [[xie2021batch]].
