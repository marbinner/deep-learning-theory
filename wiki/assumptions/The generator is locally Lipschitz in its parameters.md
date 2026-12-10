---
type: assumption
summary: The generator is a locally Lipschitz function of its parameters, and its local Lipschitz constant has a finite average over the latent prior.
axis: architecture
source: "[[arjovsky2017wasserstein]]"
locator: "Assumption 1"
review: draft
---

As a function of its parameters, the generator is locally Lipschitz between finite-dimensional spaces: at every parameter value there is a neighbourhood on which the change in its output is at most a constant, which may depend on the latent vector, times the change in the parameters. The average of that constant over the latent prior is finite.

```quote
Let $g:\mathcal{Z}\times\mathbb{R}^{d}\rightarrow\mathcal{X}$ be locally Lipschitz between finite dimensional vector spaces. We will denote $g_{\theta}(z)$ it’s evaluation on coordinates $(z,\theta)$. We say that $g$ satisfies assumption 1 for a certain probability distribution $p$ over $\mathcal{Z}$ if there are local Lipschitz constants $L(\theta,z)$ such that

$$\mathbb{E}_{z\sim p}[L(\theta,z)]<+\infty$$
```

## Remarks

- This is Assumption 1 of [[arjovsky2017wasserstein]], which the paper states in Appendix B and uses in Theorem 1. The paper notes in Corollary 1 that it holds for any feedforward network with smooth Lipschitz nonlinearities, such as the sigmoid, tanh and softplus, when the latent prior has a finite first moment; it says that the statement is true for rectifier nonlinearities too, but omits the proof.
- The assumption is on the generator alone. It does not say that the generator is a neural network, nor that the prior is Gaussian; the first moment of the prior is what the corollary adds.
- A generator that is locally Lipschitz in its parameters is continuous in them, so the continuity statement of Theorem 1 follows from this assumption as well.
