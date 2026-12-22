---
type: conjecture
status: open
summary: The source hypothesizes that the constant in the adaptive denominator sets the curvature a run can tolerate, so the last-layer norm grows until the curvature stalls it and flings the weights elsewhere.
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Section 3.1, hypotheses after the derivation of the quadratic example"
assumes: ["[[No explicit regularization]]", "[[Adam]]", "[[Cross-entropy loss]]"]
about: ["[[Slingshot mechanism]]"]
review: draft
---

The source's account of the cycles is a hypothesis, not a derivation. It has two parts. First, that the norm growth continues until the curvature of the loss surface becomes large, and that the update then throws the weights to a different region of parameter space, because the small gradient directions are amplified: the source compares this with a slingshot flinging a projectile. Second, that the constant $\xi$ in the denominator of the adaptive update sets the curvature a run can tolerate: in the quadratic example of the source, where the update subtracts a step divided by the size of the gradient plus $\xi$, the error from the cost's minimiser contracts only while the spectral norm of the cost's matrix $A$ stays below a limit that grows with $\xi$ and shrinks with the step size: `2ε/μ` in the notation of the source, against `2/μ` for gradient descent. For the small constants in use this is the stricter requirement of the two, and a smaller $\xi$ restricts the top eigenvalue of $A$ more. The source writes that update and its condition in the notation of the example, with `μ` for the step size and `\epsilon` for $\xi$, and the note keeps that notation rather than restating the condition in this wiki's symbols. The source conjectures that for deep networks a small $\xi$ requires convergence to a low-curvature local minimum, that a run which does not reach one shows the cycles, and that raising $\xi$ lifts the restriction on the curvature and with it the cycles.

> [!notation]
> - $A$ — the symmetric positive definite matrix of the source's quadratic cost.
> - $v$ — the vector of the source's quadratic cost, which it writes `B`.
> - $\tilde x_t$ — the point of the source's quadratic example at step $t$, which it writes `x_t`.
> - $e_t$ — the error $\tilde x_t - \tilde x^\star$ from the minimiser of the source's quadratic cost.
> - $c$ — the constant term of the source's quadratic cost, which it writes `C`.

```quote
We hypothesize that the norm growth continues until the curvature of the loss surface becomes large, effectively "flinging" the weights to a different region in parameter space as small gradient directions get amplified, reminiscent of the mechanics of a slingshot flinging a projectile. [...] In [4], it was observed that full batch gradient descent increases the spectral norm of the hessian to its maximum allowed value. We therefore hypothesize that for deep networks, a small value for $\epsilon$ requires convergence to a low curvature local minimum, causing a Slingshot Effect when this does not occur. Moreover, we may reasonably predict that increasing the value of $\epsilon$ would lift the restriction on the curvature, and with it evidence of Slingshot Effects.
```

## Evidence

The derivation behind the second part is the source's own and is stated for one example. In the quadratic cost $\mathcal{L}(\tilde x) = \tfrac{1}{2}\tilde x^\top A \tilde x + v^\top \tilde x + c$ with $A$ symmetric positive definite, the error $e_t$ from the minimiser $\tilde x^\star = -A^{-1}v$ obeys a linear recursion with a matrix that depends on the current error through $|A e_t| + \xi$ in each coordinate; the source writes the condition under which that matrix contracts — its spectral norm below a limit that grows with $\xi$ and shrinks with the step size, which is stricter than what gradient descent needs whenever $\xi<1$ — in the notation of the example, where `\mu` is the step size. What is proved there is a contraction condition for one quadratic in the variables of the example, not a statement about a network.

What supports the first part is the curvature measurement above: [[The curvature along the update direction peaks at the transition to a norm plateau]] reports that the curvature along the update peaks at each transition on the four algorithmic datasets, which the source reads as consistent with the cycles happening in the vicinity of high curvature. What supports the second is the experiment of varying $\xi$, which [[Grokking at the onset of slingshots]] reports: the cycles disappear as $\xi$ grows. The source itself says it lacks a satisfactory theoretical explanation and removed its attempts at a rigorous definition (Section 3.3).

## Remarks

- The source writes the constant in the denominator as `ε` and the step size as `μ`; this wiki writes the constant $\xi$, as [[Adam]] does, and the step size $\eta$ everywhere else. The quadratic example of the source uses `μ` for the step size, `A`, `B`, `C` for the cost and `x` for the point it optimizes; this note keeps `A` for the matrix because the condition is about its spectrum, and writes the other three $v$, $c$ and $\tilde x$, since `B` is the batch size and `x` an input on other pages.
- The contraction condition is stated for the update with the absolute value taken elementwise, on the error of the example, and the source does not say what happens to it for a network, where the Hessian is not constant and the denominator is a running average rather than the current gradient.
- The source names no quantity that would decide when a run reaches a low-curvature minimum, and no threshold on the curvature at which a plateau begins.