---
type: result
summary: "On power-law classes, softmax regression on m principal components has a loss that is a power of m plus a power of time, and the best split of a compute budget between the two gives a power law in compute."
rigor: proved
kind: theorem
provenance: published
source: "[[tsiolis2026sgd]]"
locator: "Theorem 3.1 and Eqs. (3.5) and (3.6), Appendix B"
assumes: ["[[Class mixture with orthonormal means and power-law class frequencies]]", "[[Linear softmax classifier on the leading principal components]]", "[[Weight matrix of the linear softmax model starts at zero]]", "[[Gradient flow on the population cross-entropy]]", "[[Cross-entropy loss]]", "[[Training time of softmax regression at most a constant over the noise of the classes]]"]
uses: ["[[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

Take a [[Class mixture with orthonormal means and power-law class frequencies]] with exponent $\alpha > 1$ and noise $\sigma > 0$. Project the inputs onto the first $m \le q/2$ principal components, estimated from a separate unlabelled sample that is large enough ([[Linear softmax classifier on the leading principal components]]). Train from zero by gradient flow on the population cross-entropy. With high probability over that sample, **for all times $t \le T = c_\star/\sigma$**, the risk is of order $\log q$ for $t \lesssim \log q$, and afterwards

$$R(t) \asymp m^{-(\alpha - 1)} \log q + (\log q)^{2 - 1/\alpha}\; t^{-(1 - 1/\alpha)}.$$

Let the compute be $C \asymp m\,q\,t$. The best split of a budget $C$ between model size and time is

$$m \asymp \left(\frac{C}{q \log q}\right)^{1/(\alpha+1)}, \qquad t \asymp (\log q)^{1/(\alpha+1)} \left(\frac{C}{q}\right)^{\alpha/(\alpha+1)},$$

and it gives

$$R \asymp (\log q)^{2\alpha/(\alpha+1)} \left(\frac{q}{C}\right)^{(\alpha - 1)/(\alpha + 1)},$$

for budgets $C \gtrsim q \log q$ at which this time is at most $T$ and this $m$ is below $q$.

```quote
Under (1.1) with fixed $\sigma^{2}>0$ and $\alpha>1$, suppose $m\leq K/2$. Define the sketch $\widehat{\bm{S}}=\bm{V}_{m}^{\top}\in\mathbb{R}^{m\times d}$, the transpose of the matrix of top $m$ eigenvectors for the second moment matrix $\widehat{\bm{G}}$ with $N$ samples. [...] For a fixed compute budget $C\asymp mKt$, the optimal choices of hyperparameters in (3.4) are given as
```

> [!notation]
> - $q$ — the number of classes.
> - $\alpha$ — the exponent with which the class frequencies fall.
> - $\omega_i$ — the frequency of class $i$.
> - $C$ — the compute: the number of components kept, times the number of classes, times the training time.
> - $T$ — the last time that the theorem covers, with a constant $c_\star$ that does not depend on the noise.
> - $c_\star$ — the constant in $T$.

## Proof

In the source, Appendix B. The projection keeps the means of the $m$ most frequent classes and sends the others close to zero. The dropped classes are never told apart, and each costs $\omega_i \log q$; their sum is the first term. The classes that are kept follow the dynamics of the full model, which gives the second term. The compute-optimal split balances the two terms.

## Remarks

- The exponents of the two terms are those of linear regression on a random projection with a power-law covariance spectrum, up to logarithms; the source makes this comparison with Lin et al. (2024).
- The source argues that a random projection would not limit the loss in this way. It keeps the distances between the class means as soon as $m \gtrsim \log q$, so a linear classifier can still tell the classes apart. The bottleneck comes from choosing the projection by variance.
- Theorem 4.3 gives the same two terms for one-pass SGD with a small enough learning rate, with the learning rate times the number of examples in place of time.
- The number of trained parameters is $m q$, so for a fixed number of classes the first term is also a power law in the number of parameters.
