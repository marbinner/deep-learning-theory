---
type: result
summary: Gradient descent with a step size below one over the smoothness constant, from an absolutely continuous initialization, converges to a strict saddle with probability zero, and to a local minimizer almost surely when the iterates converge.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2016gradient]]"
locator: "Section 4, Theorem 4.1, Corollary 4.6 and Theorem 4.8"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Small constant learning rate]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
excludes: ["[[Strict saddle]]"]
uses: ["[[Strict saddle]]", "[[Critical point]]", "[[Fixed point]]"]
models: []
architectures: []
review: draft
---

Let $\mathcal{L}$ be a twice continuously differentiable training objective with an $U$-Lipschitz gradient, and let $\theta^\star$ be a [[Strict saddle|strict saddle]] of $\mathcal{L}$: a [[Critical point|critical point]] at which the smallest eigenvalue of the Hessian is negative. Run [[Gradient descent (definition)|gradient descent]] $\theta_t = \theta_{t-1} - \eta \nabla_\theta \mathcal{L}(\theta_{t-1})$ from an initialization $\theta_0$ whose distribution is absolutely continuous with respect to Lebesgue measure, with a constant step size $0 < \eta < 1/U$. Then

$$\mathbb{P}\bigl(\lim_{t} \theta_t = \theta^\star\bigr) = 0 ,$$

so gradient descent with a small constant step size never converges to a strict saddle. If the saddle points are all strict and at most countably many, then under the same conditions on the objective and the step size the iterates converge to a saddle with probability zero (Corollary 4.6), and if the iterates converge at all they converge to a local minimizer with probability one (Theorem 4.8).

```quote
Theorem 4.1. Let $f$ be a $C^{2}$ function and $x^{*}$ be a strict saddle. Assume that $0<\alpha<\frac{1}{L}$, then

$$\Pr(\lim_{k}x_{k}=x^{*})=0.$$

That is, the gradient method never converges to saddle points, provided the step size is not chosen aggressively. Greedy methods that use precise line search may still get stuck at stationary points. However, a short-step gradient method will only converge to minimizers.
```

## Proof

The source proves it in Section 4 by applying the Stable Center Manifold theorem to the map of one step of gradient descent, which for a step size below $1/L$ is a diffeomorphism (Proposition 4.5, its inverse given by the proximal point algorithm). At the strict saddle its local stable set is a manifold of dimension equal to the number of non-negative eigenvalues of the Hessian and hence of measure zero; the set of initializations that converge to the saddle — its stable set — is a countable union of preimages of that local set under the diffeomorphism and so has measure zero too (Theorem 4.1). Corollary 4.6 extends the conclusion to a countable set of strict saddles, by a countable union of null sets, and Theorem 4.8 adds that under the conditions of Corollary 4.6, when the limit exists, it is a local minimizer with probability one.

## Remarks

- The statement is about probability, not about a rate: it says the initializations that converge to a strict saddle form a set of measure zero and says nothing about how long the escape takes. [[Gradient descent takes exponential time to escape a chain of strict saddles]] is a function on which the escape is nevertheless exponentially long.
- The strictness of the saddle is assumed; the paper says the case of degenerate critical points, those with zero eigenvalues, is more delicate. [[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]] reaches the same conclusion without the strictness of every saddle and without isolated critical points, under a bound on the Hessian at the critical points.
- The conclusion "converges to a local minimizer" is Theorem 4.8's, and it needs the iterates to converge at all, which no theorem of the source asserts: Theorem 4.8 conditions on it, and the source gives two sufficient conditions for it, compact sublevel sets and the Łojasiewicz gradient inequality (Propositions 4.9 and 4.11).
- The probability is with respect to the distribution of the initialization, which the source assumes absolutely continuous with respect to Lebesgue measure; an initialization concentrated on a lower-dimensional set is outside the theorem, as the source's own quadratic example shows, where an initialization on the $x$-axis converges to the saddle at the origin (Section 3).
- The source writes the objective `f`, the parameters `x`, the step size `$\alpha$` and the smoothness constant `L`; this wiki writes them $\mathcal{L}$, $\theta$, $\eta$ and $U$. Its own numbering of the theorems (4.1, 4.6, 4.8) is the preprint's; the published version numbers them 4, 9 and 11, and [[du2017gradient]] quotes the theorem as its Theorem 2.6.