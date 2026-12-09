---
type: result
summary: In the proportional limit on isotropic features, the risk of minimum-norm least squares in a misspecified linear model splits into four terms, which the source names.
rigor: proved
kind: theorem
provenance: published
source: "[[hastie2022surprises]]"
locator: "Theorem 4"
assumes: ["[[Misspecified linear model with unobserved features]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
models: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Assume a [[Misspecified linear model with unobserved features|misspecified linear model]] in which the combined observed and unobserved feature vector has i.i.d. entries of mean zero, unit variance and a finite moment of order $8+\eta$, for some $\eta>0$. Denote by $r$ the total signal strength and by $\kappa$ the [[signal captured by the observed features]]. Assume further [[proportional asymptotics]], so that $p/n \to \gamma$, and label noise of variance $\sigma^2$. Then the risk of the [[minimum-norm least squares estimator]] $\hat\beta$ of [[Linear regression (definition)|linear regression]], against the conditional mean of the label given every feature, converges almost surely to the two-branch expression below:

The limiting risk is

$$\begin{cases} r^2(1-\kappa) + \bigl(r^2(1-\kappa) + \sigma^2\bigr) \dfrac{\gamma}{1-\gamma} & \text{for } \gamma < 1, \\[2ex] r^2(1-\kappa) + r^2\kappa\left(1 - \dfrac{1}{\gamma}\right) + \bigl(r^2(1-\kappa) + \sigma^2\bigr) \dfrac{1}{\gamma - 1} & \text{for } \gamma > 1. \end{cases}$$

The four terms are, in order: the misspecification bias, which the source calls irreducible; the bias; the misspecification variance, the inflation of the variance by the unobserved features; and the variance. The dimension of the unobserved feature space does not appear.

> [!notation]
> - $r$ — the total signal strength: the norm of the whole coefficient vector.


```quote
Theorem 4. Assume the misspecified model (19), (20), and assume $(x,w)\sim P_{x,w}$ has i.i.d. entries with zero mean, unit variance, and a finite moment of order $8+\eta$, for some $\eta>0$. Also assume that $\|\beta\|_{2}^{2}+\|\theta\|_{2}^{2}=r^{2}$ and $\|\beta\|_{2}^{2}/r^{2}=\kappa$ for all $n,p$. Then for the min-norm least squares estimator $\hat{\beta}$ in (4), as $n,p\to\infty$, with $p/n\to\gamma$, it holds almost surely that [...]

We remark that, in the independence setting considered in Theorem 4, the dimension $q$ of the unobserved feature space does not play any role: we may equally well take $q=\infty$ for all $n,p$ (i.e., infinitely many unobserved features).

[...] The first term $r^{2}(1-\kappa)$ is the misspecification bias (irreducible). The second term, which we deem as 0 for $\gamma<1$ and $r^{2}\kappa(1-1/\gamma)$ for $\gamma>1$, is the bias. The third term, $r^{2}(1-\kappa)\gamma/(1-\gamma)$ for $\gamma<1$ and $r^{2}(1-\kappa)/( \gamma-1)$ for $\gamma>1$, is what we call the misspecification variance: the inflation in variance due to unobserved features, when we take ${\mathbb{E}}(y_{0}|x_{0})$ to be the target of estimation.
```

## Proof

In [[hastie2022surprises]], Section 5.2: the observed part of the response is handled by the substitutions $r^2 \mapsto r^2 \kappa$ and $\sigma^2 \mapsto \sigma^2 + r^2(1-\kappa)$ in the well-specified isotropic case, and the misspecification bias is computed separately.

## Remarks

- The target is the conditional mean of the label given all the features, observed and unobserved, and not the part of the label that the observed features predict; the source calls this difference the misspecification bias and says that it is irreducible.
- The statement says what the four terms are. It does not say which of them falls: for that, $\kappa$ has to be given as a function of $\gamma$, which the source does in its Section 5.3.
- With $\kappa = 1$ the statement is the risk of [[Asymptotic risk of minimum-norm least squares with isotropic features]] plus the term $r^2(1-\kappa) = 0$, as it should be.
- The source's `r` is the total signal strength and its `w`, `\theta` are the unobserved features and their coefficients; this note writes $r$, $\xi$, $\gamma^\star$, as in [[Signal captured by the observed features]]. Its `q` is the dimension of the unobserved feature space, which the theorem says plays no role.