---
type: assumption
summary: "The base estimator is strictly local, takes a default value with no data, and has the stated bias, variance and risk bounds."
axis: algorithm
source: "[[christie2024symmetry]]"
locator: "Assumption set (E)"
review: draft
---

The base estimator $f_n$ satisfies the source's Assumption set (E) with bandwidth $h_n$ and constants $b_0,v_0,c_0>0$:
- **(E1) strict locality**: conditioned on the covariates, $f_n(x)$ and $f_n(y)$ are independent whenever $\tau_{\mathcal{X}}(x,y)\ge 2h_n$;
- **(E2) default value**: $f_n(x)=0$ if the ball of radius $h_n$ around $x$ contains no training input;
- **(E3) optimality**: for $\mu$-almost all $x$ and all $n$, the pointwise risk is at most $c_0(b_0^2 h_n^{2\beta}+v_0/(n\mu(\operatorname{Ball}(x,h_n))))$; and whenever the ball $\operatorname{Ball}(x,h_n)$ of radius $h_n$ around $x$ is nonempty, the conditional bias is at most $b_0 h_n^\beta$ and the conditional variance is at most $v_0/|N_{h_n}(x)|$, where $N_{h_n}(x)$ is the set of training inputs in that ball.

Local polynomial estimators with compactly supported kernels satisfy these conditions; the source gives the details in Section 3.2 and Appendix B.

```quote
Assumption set (E):

- (E1)

(Strict Locality) Conditioned on $\mathcal{D}_{X}$, $f_{n}(x)$ and $f_{n}(y)$ are independent whenever $d(x,y)\geq 2h$;

- (E2)

(Default Value) If the ball $B_{\mathcal{X}}(x,h)$ contains no $X_{i}$, then $f_{n}(x)=0$;

- (E3)

(Optimality) There exist positive constants $B,V,C\in\mathbb{R}_{>0}$, such that for all $f\in\mathcal{F}$, for $\mu$-almost all $x$, and for all $n$:

- (a)

(Bias) If $B_{\mathcal{X}}(x,h)\cap\mathcal{D}_{X}$ is non-empty, then $|\mathbb{E}(f_{n}(x)\mid\mathcal{D}_{X})-f(x)|\leq Bh^{\beta}$;

- (b)

(Variance) If $B_{\mathcal{X}}(x,h)\cap\mathcal{D}_{X}$ is non-empty, then $\mathrm{Var}(f_{n}(x)\mid\mathcal{D}_{X})\leq\tfrac{V}{|B_{\mathcal{X}}(x,h)\cap\mathcal{D}_{X}|}$;

- (c)

(Risk) $\mathbb{E}((f_{n}(x)-f(x))^{2})\leq C\big(B^{2}h^{2\beta}+V(n\mu(B_{\mathcal{X}}(x,h)))^{-1}\big)$
```

> [!notation]
> - $h$ — the bandwidth of the base estimator; $h_n$ is its value at sample size $n$.
> - $\beta$ — the Hölder smoothness exponent of the target.
> - $b_0$, $v_0$, $c_0$ — the positive constants of the source\'s condition (E3); the source writes them `B`, `V`, `C`.
> - $\tau_{\mathcal{X}}$ — the distance on the input space; the source writes it `d`.
> - $\operatorname{Ball}(x,h_n)$ — the ball of radius $h_n$ around an evaluation point $x$ in the input space; the source writes it `B_{\mathcal{X}}(x,h)`.
> - $N_{h_n}(x)$ — the set of training inputs in the ball $\operatorname{Ball}(x,h_n)$ around $x$; the source writes it `B_{\mathcal{X}}(x,h)\cap\mathcal{D}_X`.
> - $\mu$ — the covariate probability measure.

## Remarks

- The source writes the constants of (E3) as `B`, `V`, `C`; this note writes $b_0,v_0,c_0$, since the wiki uses $B$ for the batch size.
- The source remarks that strict locality is satisfied by local polynomial estimators with a kernel supported in the interior of the unit ball, and that (E1) could be weakened to rapidly decaying covariance (Remark 3.2).
