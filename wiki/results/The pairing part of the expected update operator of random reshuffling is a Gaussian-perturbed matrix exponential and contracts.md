---
type: result
summary: The part of the expected update operator of one epoch of random reshuffling that the pairings among the samples build is the expectation of a Gaussian-perturbed matrix exponential, and its operator norm is at most one for every step size.
rigor: proved
kind: proposition
provenance: published
source: "[[liu2026why]]"
locator: "Proposition 2.5"
assumes: ["[[A quadratic finite sum with components between zero and the identity]]", "[[One epoch of random reshuffling]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
uses: ["[[Induced operator norm]]"]
models: ["[[Quadratic models of training]]"]
review: draft
---

Let $Y_1, \ldots, Y_n$ be real symmetric matrices with $V = \sum Y_i \preceq 0$, let $\xi_1, \ldots, \xi_n$ be independent standard normal random variables, and set $Z_\xi = \sum \xi_i Y_i$. Let $U$ be the part of the expected update operator $F$ of one [[One epoch of random reshuffling|epoch of reshuffling]] that the pairings among the samples build, from the decomposition $F = U + C$ of the source. Then $U$ is the expectation of a Gaussian-perturbed matrix exponential,

$$U = \mathbb{E}_\xi\bigl[\mathrm{e}^{V + \mathrm{i} Z_\xi}\bigr],$$

and its [[Induced operator norm|operator norm]] is at most one,

$$\lVert U \rVert \le \mathbb{E}_\xi\bigl[\lVert \mathrm{e}^{V + \mathrm{i} Z_\xi} \rVert\bigr] \le \mathrm{e}^{\lambda_{\max}(V)} \le 1,$$

for every step size, whether the matrices $Y_i$ commute or not and however large they are.

```quote
Proposition 2.5. Let $X_{1},\ldots,X_{n}$ be real symmetric matrices with $S=\sum_{a=1}^{n}X_{a}\preceq 0$ . Let $\xi_{1},\ldots,\xi_{n}$ be independent standard Gaussian random variables and set $Z_{\xi}=\sum_{a=1}^{n}\xi_{a}X_{a}$ . Then $H$ defined in eq. 2.4 satisfies $H=\mbox{\bf E}_{\xi}[e^{S+\mathrm{i}Z_{\xi}}].$ [...] Consequently, $\|e^{S+iZ_{\xi}}\|\leq e^{\lambda_{\max}(S)}$ . Taking the expectation gives $\|H\|\leq\mbox{\bf E}_{\xi}[\|e^{S+iZ_{\xi}}\|]\leq e^{\lambda_{\max}(S)}\leq 1.$ [...] This bound holds without assuming that the $X_{a}$ commute or are small.
```

> [!notation]
> - $U$ — the part of the expected update operator of one epoch of reshuffling that the pairings among the samples build; the source writes `H`, which the wiki's registry reserves for the Hessian.
> - $C$ — the part of the expected update operator that the cycles of length three or more build, $F = U + C$; the source writes `C` too.
> - $F$ — the expected update operator of one epoch of reshuffling, averaged over the order of the samples.
> - $V$ — the sum of the small parts $Y_i$ of the normalized update matrices; the source writes `S`, which the wiki's registry reserves for the training sample.
> - $Y_i$ — the small part of the $i$-th normalized update matrix, $Y_i = \rho^{-1} A_i - I$ with $\rho = \lVert G \rVert$ the norm of the expected one-step SGD update operator; the source writes `X_{a}`.
> - $Z_\xi$ — the Gaussian perturbation $\sum \xi_i Y_i$ of $V$.
> - $\xi_i$ — the $i$-th independent standard normal random variable that multiplies $Y_i$ in $Z_\xi$.
> - $\rho$ — the norm $\lVert G \rVert$ by which the source normalizes the update matrices.
> - $G$ — the expected update operator of one step of SGD with replacement; the source writes `G` too.
> - $A_i$ — the update matrix of one step on the $i$-th component, $A_i = I - \alpha M_i$.
> - $\alpha$ — the constant step size that multiplies each component's curvature matrix.
> - $v$ — the vector along which the bound on $\lVert \mathrm{e}^{V + \mathrm{i} Z_\xi} \rVert$ is read off.

## Proof

The proof is in the source, Appendix A.3. Wick's formula, also called Isserlis' theorem, expresses the moments of jointly centred Gaussian variables as sums over pairings, and the pairings are exactly the structure that $U$ collects: the Gaussian variables $\xi_i$ impose the pairing constraints without changing the order of the factors. For fixed $\xi$ and $v$, the curve $\mathrm{e}^{t(V + \mathrm{i} Z_\xi)} v$ satisfies $\frac{\mathrm{d}}{\mathrm{d}t} \lVert \mathrm{e}^{t(V + \mathrm{i} Z_\xi)} v \rVert^2 = 2 \, (\mathrm{e}^{t(V + \mathrm{i} Z_\xi)} v)^\star V \, (\mathrm{e}^{t(V + \mathrm{i} Z_\xi)} v) \le 2 \lambda_{\max}(V) \lVert \mathrm{e}^{t(V + \mathrm{i} Z_\xi)} v \rVert^2$, so $\lVert \mathrm{e}^{V + \mathrm{i} Z_\xi} \rVert \le \mathrm{e}^{\lambda_{\max}(V)} \le 1$ pointwise in $\xi$, and the expectation inherits the bound.

## Remarks

- This is the mechanism behind the advantage of reshuffling that the source identifies: the pairings among the samples appear at every order of the expansion and collectively induce a contraction, which the second-order analysis of the matrix variance captures at order $\alpha^2$ and says nothing about beyond.
- The bound holds without any step-size restriction: the source proves it by an energy estimate on $\mathrm{e}^{t(V + \mathrm{i} Z_\xi)} v$, since $V \preceq 0$ makes the exponential non-expansive along every vector, without assuming the matrices commute or are small; whether the full operator $F = U + C$ contracts depends on the remainder $C$, which [[Random reshuffling has the smaller expected update operator on a quadratic up to a step size of order one over the square root of the sample size|Theorem 3.4 of the source]] controls up to a step size of order $n^{-1/2}$.
- The source writes the pairing part `H`, the sum `S`, the small matrices `X_{a}` and the index `a`; this wiki writes them $U$, $V$, $Y_i$ and the index $i$, since the registry reserves `H` for the Hessian, `S` for the training sample and `X` for the matrix of the training inputs.
