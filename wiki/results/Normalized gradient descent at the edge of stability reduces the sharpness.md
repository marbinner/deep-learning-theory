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

```quote
Theorem 4.3 (Phase I). Let $\{x_{\eta}(t)\}_{t\in\mathbb{N}}$ be the iterates of Normalized GD (4) with LR $\eta$ and $x_{\eta}(0)=x_{\text{init}}\in U$. There is $T_{1}>0$ such that for any $T_{1}^{\prime}>T_{1}$, it holds that for sufficiently small $\eta$ that (1) $\max\limits_{T_{1}\leq\eta t\leq T_{1}^{\prime}}\left\|x_{\eta}(t)-\Phi(x_{\text{init}})\right\|\leq O(\eta)$ and (2) $\max\limits_{T_{1}\leq\eta t\leq T_{1}^{\prime},j\in[D]}R_{j}(x_{\eta}(t))\leq O(\eta^{2})$.

[...] Theorem 4.4 (Phase II). Let $\{x_{\eta}(t)\}_{t\in\mathbb{N}}$ be the iterates of perturbed Normalized GD (Algorithm 1) with LR $\eta$. Under Assumption 4.1 and Assumption 4.2, if the initialization $x_{\eta}(0)$ satisfy that (1) $\left\|x_{\eta}(0)-\Phi(x_{\text{init}})\right\|\leq O(\eta)$ where $x_{\text{init}}\in U$, (2) $\max_{j\in[D]}R_{j}(x_{\eta}(t))\leq O(\eta^{2})$, and additionally (3) $\min\{\left|\langle v_{1}(x_{\eta}(0)),x_{\eta}(0)-\Phi(x_{\eta}(0))\rangle\right|,-R_{1}(x_{\eta}(0))\}\geq\Omega(\eta)$, then for any time $T_{2}>0$ till which the solution of (5) exists, it holds for sufficiently small $\eta$, with probability at least $1-O(\eta^{10})$, that $\left\|\Phi(x_{\eta}(\lfloor T_{2}/\eta^{2}\rfloor))-X(T_{2})\right\|=O(\eta)$ and $\frac{1}{\lfloor T_{2}/\eta^{2}\rfloor}\sum_{t=0}^{\lfloor T_{2}/\eta^{2}\rfloor}\theta_{t}\leq O(\eta)$, where $\theta_{t}\in[0,\frac{\pi}{2}]$ denotes the angle between $\nabla^{2}L(\Phi(x_{\eta}(t)))(x_{\eta}(t)-\Phi(x_{\eta}(t)))$ and top eigenspace of $\nabla^{2}L(\Phi(x_{\eta}(t)))$.
```

> [!notation]
> - $\Phi(\theta)$ — the limit of gradient flow started at $\theta$.
> - $Z(\tau)$ — the limiting flow on the manifold of minimizers.
> - $\tau$ — time in the limiting flow.
> - $\tau_2$ — the time horizon of the limiting flow.
> - $P^\perp_{\theta,\Gamma}$ — the orthogonal projection onto the tangent space of $\Gamma$ at $\theta$.

## Proof

The source tracks the projection of the iterates onto $\Gamma$ with a second-order Taylor expansion, and shows that the movement along the manifold is the projection of the gradient of $\log\lambda_{\max}$ onto its tangent space. The theorems are stated in Section 4.3, the proof is sketched in Section 5.2, and the proofs are in Appendix C, with the omitted lemma proofs in Appendices D and E of the source.

## Remarks

- The source writes the parameter vector as `x`; the wiki writes it $\theta$.
- The source proves the analogous result for gradient descent on $\sqrt{\mathcal{L}}$ with a constant step size (Theorem 4.6).
- The perturbation is needed for the proof; the paper reports that its experiments do not need it.
- This is a result about normalized gradient descent, not about gradient descent on $\mathcal{L}$ with a constant step size.
