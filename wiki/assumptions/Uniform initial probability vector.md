---
type: assumption
summary: The exponential-weights algorithm initializes its probability vector to the uniform distribution over the experts.
axis: initialization
source: "[[orabona2019online]]"
locator: "Section 6.8, after Equation (6.12)"
uses: ["[[Exponential weights]]"]
review: draft
---

The exponential-weights algorithm starts from the uniform distribution over the experts, with every expert assigned the same initial probability. The source chooses this initial point because it minimizes the negative entropy and makes the entropy term in the regret bound at most the logarithm of the number of experts.

```quote
For example, assume that $\|\boldsymbol{g}_{t}\|_{\infty}\leq L_{\infty}$ for all $t$.
Then, using the EG algorithm from Section 6.6, we obtain the following update rule

$$x_{t+1,j}=\frac{x_{t,j}\exp(-\eta g_{t,j})}{\sum_{i=1}^{d}x_{t,i}\exp(-\eta g_{t,i})},\ j=1,\dots,d,$$

where setting $\boldsymbol{x}_{1}=[1/d,\dots,1/d]$ and $\eta=\frac{\sqrt{2\ln d}}{L_{\infty}\sqrt{T}}$. For such algorithm, the regret will be

$$\mathbb{E}[\operatorname{Regret}_{T}(\boldsymbol{e}_{i})]\leq\frac{\sqrt{2}}{2}L_{\infty}\sqrt{T\ln d},\ \forall\boldsymbol{e}_{i}~.$$
```

## Remarks

- The uniform initial vector is part of the definition of [[Exponential weights]]; the guarantee of [[Exponential weights have square-root regret against the best expert]] uses it together with the bounded losses.
- The source writes the initial vector with `d` equal entries, where `d` is the number of experts; this wiki writes $N$ for that number.
