---
type: definition
kind: quantity
summary: The entropy of a pair of random variables less the entropy of one of them, the uncertainty that remains about the first when the second is known.
source: "[[chodrow2017divergence]]"
locator: "Theorem 5"
uses: ["[[Entropy of a random variable]]"]
review: draft
---

Let $U$ and $V$ be random variables with values in finite sets and joint distribution $\mu_{UV}$. The **conditional entropy** of $U$ given $V$ is

$$\mathrm{H}(U \mid V) = \mathrm{H}(U,V) - \mathrm{H}(V) ,$$

the entropy of the pair less the entropy of $V$, where $\mathrm{H}(U,V)$ is the [[entropy of a random variable|entropy]] of the pair.

```quote
#### Theorem 5 . The conditional entropy is related to the unconditional entropy as $$H(X|Y)=H(X,Y)-H(Y)\;,$$ where $H(X,Y)$ is the entropy of the distribution $p_{X,Y}$.
```

> [!notation]
> - $V$ — a random variable with values in a finite set.

## Remarks

- The source writes the variables `X` and `Y`; here they are $U$ and $V$, because $X$ is the design matrix throughout the wiki.
- The source states the relation above as its Theorem 5; the wiki takes it as the definition, so that the conditional entropy is the entropy of the pair less the entropy of the conditioning variable.
- Conditioning cannot increase the entropy: $\mathrm{H}(U \mid V) \le \mathrm{H}(U)$ (the source's Theorem 6). [[Mutual information]] is the difference $\mathrm{H}(U) - \mathrm{H}(U \mid V)$, so this inequality is what makes it nonnegative.
