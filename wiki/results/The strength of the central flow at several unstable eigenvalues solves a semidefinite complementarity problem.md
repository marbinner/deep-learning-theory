---
type: result
summary: At several unstable eigenvalues the central flow's oscillation covariance solves a semidefinite complementarity problem over the critical subspace, and the flow holds every eigenvalue at the threshold that the gradient flow would raise.
rigor: heuristic
provenance: published
source: "[[cohen2025understanding]]"
locator: "Appendix A.2.1–A.2.2, Definitions 3 and 4"
assumes: ["[[Three-times differentiable training objective]]", "[[Gradient descent (definition)]]", "[[Central flow of gradient descent]]", "[[Critical subspace of the sharpness]]", "[[The oscillations stay in the span of the critical eigenvectors]]", "[[Small-scale networks and datasets in the central flow experiments]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Central flow]]", "[[Interacting unstable directions]]", "[[Mechanism of the edge of stability]]"]
uses: ["[[Sharpness (definition)]]"]
review: draft
---

Let $\mathcal{L}$ be a [[Three-times differentiable training objective|three-times differentiable training objective]], $\eta>0$ the step size of [[Gradient descent (definition)|gradient descent]], and $A(\theta)=\tfrac{2}{\eta}I-H(\theta)$ the residual of the stability constraint, whose kernel is the [[Critical subspace of the sharpness|critical subspace]] $\mathcal{U}(\theta)$. Write $\alpha(\theta)=\eta\nabla H(\theta)[\nabla\mathcal{L}(\theta)]$ and $\beta(\theta)=\tfrac{\eta}{2}\nabla H(\theta)\nabla H(\theta)^\top$. The [[Central flow of gradient descent|central flow]] is the trajectory $\theta_t$, for almost all $t$ — it may fail to be differentiable at the instants an eigenvalue enters or leaves the threshold — with

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t}=-\eta\left[\nabla\mathcal{L}(\theta_t)+\tfrac{1}{2}\nabla_\theta\langle H(\theta_t),C(t)\rangle\right],$$

where $C(t)$ models the covariance of the oscillations and satisfies the position-level complementarity condition $0\preceq C(t)\perp A(\theta_t)\succeq 0$ that defines the flow: the oscillations are supported in $\mathcal{U}(\theta_t)$ and the sharpness stays at most $2/\eta$. Differentiating this condition turns it, at almost all $t$, into the semidefinite complementarity problem (SDCP) over the critical subspace

$$0\preceq C(t)\perp\alpha(\theta_t)+\beta(\theta_t)[C(t)]\succeq_{\mathcal{U}(\theta_t)}0,$$

whose solution is $C(t)$. At each instant the SDCP has a unique solution when $\beta(\theta)$ is symmetric and positive definite as a linear operator over the symmetric matrices over $\mathcal{U}(\theta)$ — symmetry it has by its outer-product structure, and positive definiteness full rank of $\beta(\theta)$ on those matrices gives — and the source reports always observing the full-rank condition in its experiments. If $\beta(\theta)$ is full rank as an operator on the symmetric matrices over $\mathcal{U}(\theta)$ for all $\theta$, prior results on differential complementarity problems imply existence and uniqueness of the flow, though the source notes that uniqueness of $C(t)$ does not by itself imply uniqueness of the flow. The SDCP returns $C(t)=0$ when all eigenvalues are below $2/\eta$ and the flow is the gradient flow; a rank-one $C(t)=\sigma^2 uu^\top$ when one eigenvalue is at $2/\eta$ and the gradient flow would raise it above $2/\eta$ — otherwise $C(t)=0$ and the flow follows the gradient flow out of the edge of stability; and in general a $C(t)$ that constrains every eigenvalue currently at $2/\eta$ from rising above it, often keeping all of them fixed there.

> [!notation]
> - $C(t)$ — the covariance $\mathbb{E}[\delta_t\delta_t^\top]$ of the oscillations of the gradient descent iterates around the central flow, a positive semidefinite matrix supported in the critical subspace; the wiki uses $C(t)$ because $\Sigma$ is the input covariance in the wiki's registry; the source writes it `\Sigma(t)`.
> - $\alpha(\theta)$ — the image under $\eta\nabla H(\theta)$ of the gradient of the loss, the part of the change of the residual due to the loss; the source writes it `\alpha(w)`.
> - $\beta(\theta)$ — the linear operator that maps a covariance of the oscillations to the change of the residual it causes; the source writes it `\beta(w)`.
> - $A(\theta)$ — the residual of the stability constraint, $\tfrac{2}{\eta}I-H(\theta)$; the source writes it `A(w)`.
> - $\mathcal{U}(\theta)$ — the [[Critical subspace of the sharpness|critical subspace]], the eigenspace of $H(\theta)$ for $2/\eta$.
> - $u$ — the top Hessian eigenvector at $\theta$, when the critical subspace is one-dimensional.

```quote
We say that $\{(w(t),\Sigma(t))\}_{t\geq 0}$ follow the gradient descent central flow if, for almost all $t$, they satisfy eq. 61 along with the conditions: $0\preceq\Sigma(t)\perp A(w(t))\succeq 0$, where $A(w):=\frac{2}{\eta}I-H(w)$. [...] Recall from Section A.1.4, Lemma 1 that the SDCP eq. 69 will have a unique solution $\Sigma(t)$ when $\beta(w)$ is symmetric and positive definite as a linear operator over $\sym(\mathcal{U})$. [...] If $\beta$ is also full rank as an operator acting on $\sym(\mathcal{U}(w))$, then it is positive definite, and $\Sigma(t)$ is unique. [...] Note that existence and uniqueness of $\Sigma(t)$ does not necessarily imply existence and uniqueness of the central flow ODE. [...] Provided that $\beta(w)$ is full-rank as an operator on $\sym(\mathcal{U}(w))$ for all $w$, prior results imply existence and uniqueness for the gradient descent central flow (see Section A.6). [...] One unstable eigenvalue: If one Hessian eigenvalue is at $2/\eta$, and if the gradient flow would increase this eigenvalue above $2/\eta$, then our analysis reduces to that of Section 3.2.1. [...] On the other hand, if the gradient flow would decrease this eigenvalue below $2/\eta$, then $\Sigma(t)=0$, and the central flow will follow the gradient flow out of the edge of stability.
```

## Derivation

The source decomposes the iterates as $\theta_t = \theta(t) + \delta_t$ with $\mathbb{E}[\delta_t]=0$ and $C(t)=\mathbb{E}[\delta_t\delta_t^\top]$ under [[The oscillations stay in the span of the critical eigenvectors]], Taylor-expands the gradient around the time-averaged iterate, and time-averages: the third-order term becomes an implicit curvature penalty $\tfrac{1}{2}\nabla_\theta\langle H(\theta),C(t)\rangle$ whose strength is the covariance of the oscillations (Section 3.2.2, Eqs. (17)–(19)). Three conditions pin $C(t)$ down: it is positive semidefinite as a covariance, the sharpness stays at most $2/\eta$, and the oscillations live in the critical subspace; these are equivalent to the complementarity relation $0\preceq C\perp A(\theta)\succeq 0$ (Appendix A.2.1, Eqs. (63)–(65)). Differentiating the complementarity relation turns it into one between $C(t)$ and the time derivative of $A(\theta)$, which is affine in $C(t)$, giving the SDCP of Eq. (70) (Appendix A.2.2). The derivation is a heuristic time-averaging argument, not a proof that the flow approximates the iterates; the source's evidence for that is its experiments.

## Remarks

- The source writes the parameters as `w`, the loss as `L(w)`, the sharpness as `S(w)`, the residual as `A(w)`, and the solution set of the SDCP over $\mathcal{U}$ as `\sdcp_{\mathcal{U}}(\alpha,\beta)`; the wiki writes $\theta$, $\mathcal{L}$, $\lambda_{\max}(H(\theta))$ and states the symbols in words.
- When the critical subspace is one-dimensional the SDCP reduces to the scalar $\sigma^2=\max(-2\nabla\mathcal{L}(\theta)^\top\nabla\lambda_{\max}(H(\theta)) \,/\, \lVert\nabla\lambda_{\max}(H(\theta))\rVert^2,\,0)$ and the flow becomes the sharpness-penalized gradient flow ([[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow]]).
- At almost all times the SDCP solution coincides with the unique $C$ that keeps every eigenvalue at $2/\eta$ fixed, found by a linear inverse; but that $C$ may fail to be positive semidefinite and would never let an eigenvalue leave the threshold, so it does not define the flow (Section 3.2.2, footnote 3).
- The existence and uniqueness of the flow itself is invoked from prior results on differential complementarity problems, not proved in the source (Appendix A.2.2).
- On [[Mechanism of the edge of stability]]: the problem asks a solution to handle several unstable eigenvalues; the SDCP here is that case of the central-flow account — its solution $C(t)$ constrains every eigenvalue at $2/\eta$ from rising above it — so the note states the multi-eigenvalue mechanism the source proposes, as heuristic reasoning.