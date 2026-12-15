---
type: definition
kind: quantity
summary: The expected negative logarithm of the conditional probability of a random variable given another; equivalently, the entropy of the pair less the entropy of the conditioning variable.
source: "[[chodrow2017divergence]]"
locator: "Definition 7 and Theorem 5"
uses: ["[[Entropy of a random variable]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $U$ and $V$ be random variables with values in finite sets and joint distribution $\mu_{UV}$. The **conditional entropy** of $U$ given $V$ is

$$\mathrm{H}(U \mid V) = -\sum_{u, v} \mu_{U V}(u, v) \log \mu_{U \mid V}(u \mid v) ,$$

the sum being over the values $u$ and $v$ of the two variables; it is also the entropy of the pair less the entropy of $V$,

$$\mathrm{H}(U \mid V) = \mathrm{H}(U,V) - \mathrm{H}(V) ,$$

where $\mathrm{H}(U,V)$ is the [[entropy of a random variable|entropy]] of the pair.

```quote
#### Definition 7 (Conditional Entropy) . The conditional entropy of $X$ given $Y$ is $$H(X|Y)\triangleq\sum_{x,y\in\mathcal{X}\times\mathcal{Y}}p_{X,Y}(x,y)\log p_{X|Y}(x|y)\;.$$ [...] #### Theorem 5 . The conditional entropy is related to the unconditional entropy as $$H(X|Y)=H(X,Y)-H(Y),$$ where $H(X,Y)$ is the entropy of the distribution $p_{X,Y}$.
```

> [!notation]
> - $V$ — a random variable with values in a finite set.
> - $u$, $v$ — one value of $U$ and one value of $V$ in the sums of the note.

## Remarks

- The source writes the variables `X` and `Y`; here they are $U$ and $V$, because $X$ is the design matrix throughout the wiki.
- The source states the quantity as a sum over the pair in its Definition 7, without the minus sign; the note writes it with the minus sign, as the expected value of $-\log \mu_{U \mid V}(U \mid V)$. The source's own example confirms the minus sign: for the suit-and-color game it computes the conditional entropy of the suit given the color as $\log 2$, and the sum without the minus sign would give $-\log 2$.
- Its Theorem 5 states that this equals the entropy of the pair less the entropy of the conditioning variable, which the source says follows by writing the conditional probability as the joint over the marginal, taking logs, and taking the expectation under the joint (the remark after the theorem).
- Conditioning cannot increase the entropy: $\mathrm{H}(U \mid V) \le \mathrm{H}(U)$ (the source's Theorem 6). [[Mutual information]] is the difference $\mathrm{H}(U) - \mathrm{H}(U \mid V)$, so this inequality is what makes it nonnegative.
