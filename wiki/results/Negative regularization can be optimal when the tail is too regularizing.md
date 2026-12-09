---
type: result
summary: With independent data coordinates and a signal whose signs are random, the optimal ridge penalty is negative when the noise and the tail signal are small and the effective rank of the tail jumps abruptly.
rigor: proved
kind: theorem
provenance: published
source: "[[tsigler2022benign]]"
locator: "Theorem 19"
assumes: ["[[Sub-Gaussian linear regression with correlated covariates]]", "[[More parameters than samples]]", "[[Linear regression (definition)]]", "[[Ridge estimator]]", "[[Independent coordinates]]", "[[Sign-symmetric coefficient prior]]"]
independent-of: [initialization]
about: ["[[Effective ridge regularization]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume [[Sub-Gaussian linear regression with correlated covariates]] in $\mathbb{R}^p$ with [[more parameters than samples]], $p > n$, and eigenvalues $\nu_i$ of $\Sigma$. Let the data have [[independent coordinates]], and let the coefficient vector be drawn from the [[sign-symmetric coefficient prior]] around a fixed vector $\bar\theta$. Write $r_k(0) = \sum_{i>k}\nu_i / \nu_{k+1}$ for the effective rank of the tail at zero penalty. Then there are constants $b$ and $C$, depending only on $\varpi$, such that, taking $k = \min\{j : r_j(0) > C\,n\}$ with $k < n/C$, the value of $\lambda$ that minimizes $\mathbb{E}_{\theta^\star} \mathcal{B} + \psi^2 \mathcal{V}$ is negative with probability at least $1 - C \exp(-n/C)$, provided that

- the noise is small, $\psi^2 \le C^{-1} \lVert\bar\theta_{0:k}\rVert_{\Sigma_{0:k}^{-1}}^2 \min\left( \frac{\left(\sum_{i>k}\nu_i\right)^2}{nk}, \frac{\left(\sum_{i>k}\nu_i\right)^4}{n^3 \sum_{i>k}\nu_i^2} \right)$;
- the effective rank of the tail jumps, $r_k(0)/n > C$;
- the signal in the tail is small, $\lVert\bar\theta_{k:\infty}\rVert_{\Sigma_{k:\infty}}^2 \le C^{-1} \lVert\bar\theta_{0:k}\rVert_{\Sigma_{0:k}^{-1}}^2 \left( \frac{\sum_{i>k}\nu_i}{n} \right)^2$.

The minimizer is over the penalty of the [[ridge estimator]]; the expectation is over the draw of $\theta^\star$ from the prior.

> [!notation]
> - $C$ — a constant that depends only on the sub-Gaussian parameter of the inputs, the negative-penalty constant and the condition-number bound.
> - $\rho_k(0)$ — the source's ratio of the effective rank of the tail to the sample size: $r_k(\Sigma)/n$ at $\lambda = 0$, and the same ratio with $\lambda + \sum_{i>k}\nu_i$ in place of the tail energy at a penalty $\lambda$.

```quote
###### Theorem 19.

There exist constants $b$ and $c$ that only depend on $\sigma_{x}$ such that the following holds. Suppose that assumptions PriorSigns( ¯ θ )$(\bar{\theta})$ and IndepCoord hold. Take $k=\min\{\kappa:\rho_{\kappa}(0)>b\}$ and suppose that $k<n/c$. The value of $\lambda$ that minimizes $\mathbb{E}_{\theta^{*}}B+v_{\varepsilon}V$ will be negative with probability at least $1-ce^{-n/c}$ if the following conditions are satisfied: [...] jump in effective rank: $\displaystyle\rho_{k}(0)>$ $\displaystyle c,$ [...] small signal in the tail: $\displaystyle\|\bar{\theta}_{k:\infty}\|_{\Sigma_{k:\infty}}^{2}\leq$ $\displaystyle\frac{1}{c}\|\bar{\theta}_{0:k}\|_{\Sigma_{0:k}^{-1}}^{2}\left(\frac{\sum_{i>k}\lambda_{i}}{n}\right)^{2}.$
```

## Proof

In [[tsigler2022benign]], Theorem 19, from Lemma 17 (a lower bound on the expected bias for every non-negative penalty) and Lemma 18 (an upper bound on the excess risk for some negative penalty), both proved in Appendix J under independent coordinates and the sign prior.

## Remarks

- The source writes `v_{\varepsilon}^{2}` for the noise variance, this note writes $\psi^2$; its `\lambda_i` are the $\nu_i$ of [[effective rank of a covariance]]; its `\sigma_x` is $\varpi$. The source's ratio of the effective rank of the tail to the sample size at zero penalty (their Section 3.4 and Section 8) is $r_k(0)/n$ here. Its constants `b` and `c` are both $C$ here, and its Theorem 19 takes $k$ as the minimum $j$ for which that ratio exceeds a constant $b$; this note absorbs that constant into $C$ and states the jump as $r_k(0) > C\,n$.
- The quote keeps the source's three condition labels; the small-noise condition between the first and the second is left out and stands in the statement.
- The variance term decreases in $\lambda$ (their Section 8), so negative regularization cannot help with damping the noise; it helps by weakening the regularization that the tail imposes on the first $k$ directions, which the smallness conditions on the noise and on the tail signal allow.
- The authors state that the conditions are sufficient and that they do not know whether they are also necessary (their Section 8).
- The penalty that minimizes the bound is not required to be positive; the [[ridge estimator]] with a negative penalty is defined by its formula. It is given in closed form, so nothing is initialized.
- $\mathcal{B}$ and $\mathcal{V}$ are the two terms of the [[out-of-sample prediction risk]], the second divided by the variance of the noise.