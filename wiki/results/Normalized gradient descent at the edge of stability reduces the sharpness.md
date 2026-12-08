---
type: result
summary: For normalized gradient descent on a smooth loss whose minimizers form a manifold, the second phase follows a flow on the manifold that decreases the largest Hessian eigenvalue.
rigor: proved
kind: theorem
provenance: published
source: "[[arora2022understanding]]"
locator: "Theorems 4.3 and 4.4"
assumes: ["[[Manifold of local minimizers with a maximal-rank Hessian]]", "[[Positive eigengap on the minimizer manifold]]"]
about: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ satisfy [[Manifold of local minimizers with a maximal-rank Hessian]] and [[Positive eigengap on the minimizer manifold]], and let $\theta_t$ be the iterates of normalized gradient descent

$$\theta_{t+1}=\theta_t-\eta\frac{\nabla_\theta\mathcal{L}(\theta_t)}{\lVert\nabla_\theta\mathcal{L}(\theta_t)\rVert}$$

with step size $\eta>0$, started from an initialization $\theta_0\in U$ that satisfies the conditions of the source's Theorem 4.4. Let $\Phi(\theta)$ be the limit of gradient flow from $\theta$. Then, for sufficiently small $\eta$, the iterates have two phases. In the first, $\Phi(\theta_t)$ approaches $\Phi(\theta_0)$ and the iterates come within $O(\eta)$ of the manifold. In the second, with probability at least $1-O(\eta^{10})$, for any time horizon $\tau_2>0$ until the flow below exists, at time $t=\lfloor \tau_2/\eta^2\rfloor$,

$$\lVert \Phi(\theta_t)-Z(\tau_2)\rVert=O(\eta),$$

where $Z$ is the flow on $\Gamma$ that solves

$$Z(\tau)=\Phi(\theta_0)-\frac{1}{4}\int_0^\tau P^\perp_{Z(\tau'),\Gamma}\nabla_\theta\log\lambda_{\max}\bigl(H(Z(\tau'))\bigr)\,\mathrm{d}\tau',\qquad Z(\tau)\in\Gamma.$$

The average angle between $\nabla_\theta^2\mathcal{L}(\Phi(\theta_t))(\theta_t-\Phi(\theta_t))$ and the top eigenspace of $\nabla_\theta^2\mathcal{L}(\Phi(\theta_t))$ is $O(\eta)$ over the second phase. The theorem is stated for the perturbed iteration that adds a perturbation of order $\eta^{100}$ every $\eta^{-0.1}$ steps.

> [!notation]
> - $\Phi(\theta)$ — the limit of gradient flow started at $\theta$.
> - $Z(\tau)$ — the limiting flow on the manifold of minimizers.
> - $\tau$ — time in the limiting flow.
> - $\tau_2$ — the time horizon of the limiting flow.
> - $P^\perp_{\theta,\Gamma}$ — the orthogonal projection onto the tangent space of $\Gamma$ at $\theta$.

## Proof

The source tracks the projection of the iterates onto $\Gamma$ with a second-order Taylor expansion, and shows that the movement along the manifold is the projection of the gradient of $\log\lambda_{\max}$ onto its tangent space. The proof is in Sections 4.3 and 5.2 and Appendix C of the source.

## Remarks

- The source writes the parameter vector as `x`; the wiki writes it $\theta$.
- The source proves the analogous result for gradient descent on $\sqrt{\mathcal{L}}$ with a constant step size (Theorem 4.6).
- The perturbation is needed for the proof; the paper reports that its experiments do not need it.
- This is a result about normalized gradient descent, not about gradient descent on $\mathcal{L}$ with a constant step size.
