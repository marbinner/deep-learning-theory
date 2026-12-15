---
type: definition
kind: quantity
summary: The divergence between the joint distribution of two random variables and the product of their marginals, equal to the entropy of one less its conditional entropy given the other.
source: "[[chodrow2017divergence]]"
locator: "Definition 8 and Theorem 7"
uses: ["[[Entropy of a random variable]]", "[[Conditional entropy]]", "[[Kullback-Leibler divergence]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $U$ and $V$ be random variables with values in finite sets, joint distribution $\mu_{UV}$ and marginals $\mu_U$ and $\mu_V$. The **mutual information** between $U$ and $V$ is

$$\mathrm{I}(U;V) = \operatorname{KL}\bigl(\mu_{UV} \,\Vert\, \mu_U \otimes \mu_V\bigr) = \mathrm{H}(U) - \mathrm{H}(U \mid V) ,$$

the [[Kullback-Leibler divergence|divergence]] of the product of the marginals from the joint distribution, which is also the [[entropy of a random variable|entropy]] of $U$ less its [[conditional entropy]] given $V$.

```quote
#### Definition 8 (Mutual Information) . The mutual information $I(X,Y)$ in $Y$ about $X$ is $$I(X,Y)\triangleq H(X)-H(X|Y).$$ [...] #### Theorem 7 . The mutual information may also be written as: $$I(X,Y)=d(p_{X,Y},p_{X}\otimes p_{Y})$$
```

> [!notation]
> - $\mathrm{I}$ — the mutual information between two random variables, in nats.

## Remarks

- The source writes the mutual information `I(X,Y)`; here it is $\mathrm{I}(U;V)$, with the semicolon that the wiki uses between the two variables and the variables named $U$ and $V$. The source proves that the quantity is symmetric (its Corollary 2), so the order does not matter.
- The source defines it as the entropy less the conditional entropy and proves that it equals the divergence between the joint distribution and the product of the marginals (its Definition 8 and Theorem 7). The wiki writes the divergence first, because that is the form in which [[Input-output mutual information]] uses it.
- The mutual information is nonnegative and vanishes exactly when the two variables are independent ([[Mutual information is nonnegative and vanishes only for independent variables]]).
