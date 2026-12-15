---
type: definition
kind: quantity
summary: The expected mutual information between two random variables given the value of a third, the information one carries about the other after the third is known.
source: "[[chodrow2017divergence]]"
locator: "Definition 9"
uses: ["[[Mutual information]]", "[[Kullback-Leibler divergence]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $U$, $V$ and $T$ be random variables with values in finite sets, and let $\mu_{UV \mid T=t}$ be the joint distribution of $U$ and $V$ given $T = t$. The **conditional mutual information** of $U$ and $V$ given $T$ is

$$\mathrm{I}(U;V \mid T) = \sum_{t \in \mathcal{T}} \mu_T(t) \operatorname{KL}\bigl(\mu_{UV \mid T=t} \,\Vert\, \mu_{U \mid T=t} \otimes \mu_{V \mid T=t}\bigr) ,$$

the average over the values of $T$ of the [[mutual information]] between $U$ and $V$ in the conditional distribution.

```quote
#### Definition 9 (Conditional Mutual Information) . The conditional mutual information of $X$ and $Y$ given $Z$ is $$I(X,Y|Z)=\sum_{z\in\mathcal{Z}}p_{Z}(z)d(p_{X,Y|Z=z},p_{X|Z=z}\otimes p_{Y|Z=z}).$$
```

> [!notation]
> - $T$ — a random variable with values in a finite set.
> - $\mathcal{T}$ — the finite set of values that $T$ takes.

## Remarks

- The source writes the variables `X`, `Y` and `Z` and the divergence `d`; here they are $U$, $V$ and $T$ and $\operatorname{KL}$.
- Knowing $T$ can either increase or decrease the information that $V$ carries about $U$: the source notes that both $\mathrm{I}(U;V \mid T) > \mathrm{I}(U;V)$ and the reverse can hold (the remark after its Definition 9).
- The conditional mutual information is the second term of the [[chain rule for mutual information]], and it is what the [[generalization error is bounded by the conditional mutual information of a supersample|conditional information bound]] uses.
