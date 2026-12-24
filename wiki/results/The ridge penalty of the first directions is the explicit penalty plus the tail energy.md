---
type: result
summary: In upper bounds on the bias and variance of ridge regression, the explicit penalty and the energy of the tail of the covariance enter only as their sum, an effective penalty on the first directions.
rigor: proved
kind: theorem
provenance: published
source: "[[tsigler2022benign]]"
locator: "Theorem 1"
assumes: ["[[Sub-Gaussian linear regression with correlated covariates]]", "[[More parameters than samples]]", "[[Linear regression (definition)]]", "[[Ridge estimator]]", "[[Noncritical ridge regularization]]", "[[Bounded condition number of the tail Gram matrix]]"]
independent-of: [initialization]
uses: ["[[Effective rank of a covariance]]"]
quantity: ["[[Out-of-sample prediction risk]]"]
about: ["[[Effective ridge regularization]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume [[Sub-Gaussian linear regression with correlated covariates]] in $\mathbb{R}^p$ with [[more parameters than samples]], $p > n$, and eigenvalues $\nu_i$ of $\Sigma$ as in [[effective rank of a covariance]]. Fix a split after $k$ directions, assume [[Noncritical ridge regularization]] with constant $\tau$ and [[Bounded condition number of the tail Gram matrix]] with parameters $\Delta$ and $\kappa$, and let

$$G = \lambda I_n + X X^\top, \qquad \hat\theta = X^\top G^{-1} y ,$$

be the [[ridge estimator]], with bias and variance $\mathcal{B} = \lVert\hat\theta(X\theta^\star)-\theta^\star\rVert_\Sigma^2$ and $\mathcal{V} = \operatorname{tr}(G^{-1}X\Sigma X^\top G^{-1})$. There is a constant $C$, depending only on $\varpi$, $\tau$ and $\kappa$, such that for $k < n/C$ and $\Delta < 1 - C \exp(-n/C)$, with probability at least $1 - \Delta - C \exp(-n/C)$,

$$\frac{\mathcal{B}}{C} \le \lVert\theta^\star_{k:\infty}\rVert_{\Sigma_{k:\infty}}^2 + \lVert\theta^\star_{0:k}\rVert_{\Sigma_{0:k}^{-1}}^2 \left(\frac{\lambda+\sum_{i>k}\nu_i}{n}\right)^2 ,$$

and

$$\frac{\mathcal{V}}{C} \le \frac{k}{n} + \frac{n\sum_{i>k}\nu_i^2}{\left(\lambda+\sum_{i>k}\nu_i\right)^2} .$$

The bound on the bias is the energy of the signal that the tail leaves unestimated, plus the square of the norm of the signal in the first $k$ directions under $\Sigma_{0:k}^{-1}$, at the effective penalty $\lambda+\sum_{i>k}\nu_i$: the explicit penalty and the energy of the tail enter it together. The bound on the variance is the classical $k/n$ term of the first $k$ directions plus a tail term that the same effective penalty shrinks.

> [!notation]
> - $G$ — the Gram matrix of the training inputs, shifted by the ridge penalty.
> - $C$ — a constant that depends only on the sub-Gaussian parameter of the inputs, the negative-penalty constant and the condition-number bound.

```quote
###### Theorem 1.

Fix any constants $b>0,$ $\gamma\in[0,1),$ $L>0.$ Denote

$$k^{*}=\min\{\kappa:\rho_{\kappa}>b\}.$$

There exists a constant $c$ which only depends on $\sigma_{x}$, $b$, $\gamma$, $L$ such that the following holds: suppose NoncritReg( k , γ )$(\bar{k},\gamma)$ and CondNum( k , δ , L )$(\bar{k},\delta,L)$ are satisfied for some $\bar{k}<n/c$ and $\delta<1-ce^{-n/c}$. Take $k=\min(\bar{k},k^{*})$. Then with probability at least $1-ce^{-n/c}-\delta$

$\displaystyle B/c\leq$ $\displaystyle\|\theta^{*}_{k:\infty}\|_{\Sigma_{k:\infty}}^{2}+\|\theta_{0:k}^{*}\|_{\Sigma_{0:k}^{-1}}^{2}\left(\frac{\lambda+\sum_{i>k}\lambda_{i}}{n}\right)^{2},$ (4)

$\displaystyle V/c\leq$ $\displaystyle\frac{k}{n}+\frac{n\sum_{i>k}\lambda_{i}^{2}}{\left(\lambda+\sum_{i>k}\lambda_{i}\right)^{2}}.$ (5)
```

## Proof

In [[tsigler2022benign]], Theorem 1, proved in Section 4 from Corollary 6 and Lemma 11; Corollary 6 is proved in Appendix I.1.

## Remarks

- The source writes `\lambda_i` for the eigenvalues and $\lambda$ for the penalty; this note writes $\nu_i$ for the eigenvalues and keeps $\lambda$ for the penalty. The source's constant `c` is $C$ here, its `\gamma` is $\tau$, its `L` is $\kappa$ and its `\delta` is $\Delta$.
- The source's split is the smallest $\kappa$ for which the ratio of the effective rank of the tail to the sample size exceeds a constant $b$; its Theorem 1 takes $k$ as the minimum of this split and a $\bar k$ that the assumptions hold for. [[Effective rank of a covariance]] gives $r_k(\Sigma)$ at $\lambda = 0$, and that ratio is $r_k(\Sigma)/n$; the source replaces the tail energy in $r_k$ with $\lambda + \sum_{i>k}\lambda_i$ at a penalty $\lambda$ (their Section 3.2).
- The bias bound says that the first $k$ directions are estimated as in ridge regression with penalty $\lambda+\sum_{i>k}\nu_i$: in the source's Section 3.3 the full regularization is the explicitly imposed part $\lambda$ plus the energy of the tail, which it calls implicit regularization, and in Section 7.1 the same reading is drawn from Equations (6)–(7) by comparison with the classical in-sample bias and variance of ridge regression.
- [[Ridge regularization preserves benign overfitting in the tail]] is the same statement with the split $k$ fixed to that of the source's Corollary 6 and the conclusion read as benign overfitting; this note names the split $k$ itself and keeps the statement of Theorem 1.
- The predictor is linear, as in [[Linear regression (definition)|linear regression]], and the penalty may be negative, as far as [[noncritical ridge regularization]] allows; the [[ridge estimator]] is then defined by its formula and minimizes no objective. It is given in closed form, so nothing is initialized.
- $\mathcal{B}$ and $\mathcal{V}$ are the two terms of the [[out-of-sample prediction risk]], the second divided by the variance of the noise.