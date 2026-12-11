---
type: result
summary: With a low-rank linear representation learned from many source tasks, the excess risk of a new task falls as md over nT plus m over n0, against d over n0 for learning the task alone.
rigor: proved
kind: theorem
provenance: published
source: "[[du2021fewshot]]"
locator: "Theorem 4.1"
assumes: ["[[Two-stage transfer learning (definition)]]", "[[Low-rank linear representation]]", "[[Squared loss]]", "[[Subgaussian task inputs]]", "[[Covariance dominance of the source tasks]]", "[[Realizable composite target]]", "[[Gaussian label noise]]", "[[Well-conditioned source task vectors]]", "[[Isotropic target task distribution]]", "[[Few-shot regime with enough source samples]]"]
independent-of: [initialization]
quantity: ["[[Transfer learning risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Representation learning for transfer]]"]
review: draft
---

Take [[Two-stage transfer learning (definition)]] with $T$ source tasks, $n$ samples from each and $n_0$ samples from the target task, with a [[Low-rank linear representation]] into $m$ features and the [[squared loss]], the inputs of the tasks [[Subgaussian task inputs|subgaussian after whitening]], the source covariances [[Covariance dominance of the source tasks|dominating the target covariance]], the true representation and task functions [[Realizable composite target|realizable]], the labels corrupted by [[Gaussian label noise]], the source tasks [[Well-conditioned source task vectors|well conditioned]], the target task vector drawn from an [[Isotropic target task distribution]], and the sizes in the [[Few-shot regime with enough source samples]].

Let $\kappa$ be the ratio of the largest to the smallest eigenvalue of the source input covariances, and let $\sigma^2$ be the variance of the [[Gaussian label noise|label noise]]. Then, with probability at least $1-\delta$ over the draw of the data, the [[Transfer learning risk]] of the predictor, averaged over the target task vector, satisfies

$$\mathbb{E}_{w_0^\star \sim \mu}\bigl[\operatorname{TR}\bigr] \lesssim \sigma^2 \left( \frac{m\, d \log(\kappa n)}{\zeta\, n T} + \frac{m + \log(1/\delta)}{n_0} \right),$$

up to constants.

```quote
Then with probability at least $1-\delta$ over the samples, the expected excess risk of the learned predictor ${\bm{x}}\mapsto\hat{{\bm{w}}}_{T+1}^{\top}\hat{B}{\bm{x}}$ on the target task satisfies [...] $\displaystyle\operatorname{\mathbb{E}}_{{\bm{w}}_{T+1}^{*}\sim\nu}[\mathrm{ER}(\hat{B},\hat{{\bm{w}}}_{T+1})]\lesssim\,\sigma^{2}\left(\frac{kd\log(\kappa n_{1})}{cn_{1}T}+\frac{k+\log\frac{1}{\delta}}{n_{2}}\right).$
```

> [!notation]
> - $\kappa$ — the ratio of the largest to the smallest eigenvalue of the source input covariances.

## Proof

In the source, Appendix A. The empirical risk minimizer of the first stage is compared with the true composite through the optimality of the fit, which bounds the part of the true representation that the learned representation misses on the source tasks; the rank of the difference is at most $2m$, so the bound carries the factor $d$ over the pooled sample size $n T$. The covariance dominance turns that bound into one on the target covariance, and the conditioning of the task vectors divides it by $\lambda_{\min}(\sum_j w_j^\star w_j^{\star\top}) \gtrsim T/m$. The second stage adds the error of fitting the head on the target task, whose bias term is the part of the target composite that the learned representation misses and whose variance term is a chi-squared variable with $m$ degrees of freedom.

## Remarks

- The source writes the constant of covariance dominance as `c`, the target task as `T+1`, the number of features as `k` and the representation matrix as `B`; this note writes $\zeta$, task $0$, $m$ and $A$, as the conditions it names do. It writes the excess risk of the source as $\operatorname{TR}$, the [[Transfer learning risk]], which is the same quantity.
- The first term is the price of learning the representation: it falls with all $n T$ samples of the source tasks, not with $T$ alone, and it carries the ambient dimension $d$. The second term is the price of the head on the new task: it carries only the dimension $m$ of the representation. The source states the comparison as a sample complexity: the baseline for linear regression is of order $d$ samples, and the bound replaces that by of order $m$ once the first term is small (Section 4).
- The bound is for a target head fitted by least squares on the frozen representation; the source does not analyse a target task trained jointly with the representation (Section 3).
