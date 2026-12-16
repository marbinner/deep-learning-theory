---
type: assumption
summary: "At each iteration the discriminator maximizes its expected score difference between target and generator, and the generator minimizes its negative expected score."
axis: objective
source: "[[arora2017generalization]]"
locator: "Appendix C, Algorithm 1"
review: draft
---

At each iteration the discriminator chooses its three angular parameters to maximize the difference between its expected score on the true distribution and its expected score on the generator's distribution. The generator then chooses its three angles to minimize the negative of its expected score under that discriminator, equivalently to maximize its expected score.

```quote
We will analyze the “best response” procedure (as in Algorithm 1). We say the procedure converges if $\lim_{i\to\infty}\phi^{i}$ and $\lim_{i\to\infty}\theta^{i}$ exist.

Initialize $\theta^{0}$.

for $i=1$ to $T$ do

Let $\phi^{i}=\arg\max_{\phi}\E_{\tau\sim\mathcal{D}_{true}}[D_{\phi}(\tau)]-\E_{\tau\sim G(\theta)}[D_{\phi}(\tau)].$

Let $\theta^{i}=\arg\min_{\theta}-\E_{\tau\sim G(\theta)}[D_{\phi}(\tau)].$

end for

Algorithm 1 Best Response
```

## Remarks

- The source denotes the discriminator's three angles by $\varphi$ and the generator's by $\theta$; this note states the objective in words without introducing symbols beyond the source's.
- The best-response update rule that applies these two objectives is [[Best-response training]].
