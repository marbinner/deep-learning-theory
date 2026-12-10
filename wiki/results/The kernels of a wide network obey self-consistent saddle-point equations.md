---
type: result
summary: In the limit of infinite width at fixed feature-learning strength, the feature and gradient kernels of every layer equal their averages over a single-neuron stochastic process that those same kernels determine.
rigor: heuristic
provenance: published
source: "[[bordelon2022self]]"
locator: "Section 3.2, Eqs. (9) and (10)"
assumes: ["[[Feature-learning parameterization]]", "[[Infinite width at a fixed feature-learning strength]]", "[[Gradient flow (definition)]]"]
uses: ["[[Feature and gradient kernels]]"]
independent-of: [data, target]
review: draft
---

Let a fully connected network in the [[Feature-learning parameterization]] with $L$ hidden layers be trained by [[Gradient flow (definition)|gradient flow]] on a differentiable loss, in the limit of [[Infinite width at a fixed feature-learning strength|infinite width at a fixed feature-learning strength]] $\gamma_0$. Write $\Phi^{(l)}$ and $G^{(l)}$ for the [[Feature and gradient kernels|feature and gradient kernels]] of layer $l$, and let $h^{(l)}_i(t)$ and $z^{(l)}_i(t)$ be the pre-activation and the pre-gradient of one neuron of layer $l$ on the training input $x_i$ at time $t$, and $\Delta_i(t)=-\partial \ell/\partial f(x_i)$ the derivative of the loss at the prediction of $x_i$.

Then the kernels of every layer are the averages

$$\Phi^{(l)}_{ij}(t,t')=\bigl\langle \varphi\bigl(h^{(l)}_i(t)\bigr)\,\varphi\bigl(h^{(l)}_j(t')\bigr)\bigr\rangle,\qquad G^{(l)}_{ij}(t,t')=\bigl\langle g^{(l)}_i(t)\,g^{(l)}_j(t')\bigr\rangle,$$

over the stochastic process in which the fields of layer $l$ solve

$$h^{(l)}_i(t)=u^{(l)}_i(t)+\gamma_0\int_0^t\mathrm{d}t'\sum_{j=1}^{n}\Bigl[A^{(l-1)}_{ij}(t,t')+\Delta_j(t')\,\Phi^{(l-1)}_{ij}(t,t')\Bigr]z^{(l)}_j(t')\,\varphi'\bigl(h^{(l)}_j(t')\bigr),$$

$$z^{(l)}_i(t)=r^{(l)}_i(t)+\gamma_0\int_0^t\mathrm{d}t'\sum_{j=1}^{n}\Bigl[C^{(l)}_{ij}(t,t')+\Delta_j(t')\,G^{(l+1)}_{ij}(t,t')\Bigr]\varphi\bigl(h^{(l)}_j(t')\bigr),$$

where $u^{(l)}$ and $r^{(l)}$ are centred Gaussian processes with $\langle u^{(l)}_i(t)u^{(l)}_j(t')\rangle=\Phi^{(l-1)}_{ij}(t,t')$ and $\langle r^{(l)}_i(t)r^{(l)}_j(t')\rangle=G^{(l+1)}_{ij}(t,t')$, with the base cases $\Phi^{(0)}_{ij}=x_i^\top x_j/d$, $G^{(L+1)}_{ij}=1$ and $A^{(0)}=C^{(L)}=0$. The kernels $A^{(l)}$ and $C^{(l)}$ are the responses of the fields to the noise, defined in the source as derivatives of $\varphi(h^{(l)})$ and of $g^{(l+1)}$ with respect to $r^{(l)}$ and $u^{(l+1)}$. The equations are self-consistent: the kernels on the right are the averages on the left.

> [!notation]
> - $z^{(l)}_i(t)$ — the pre-gradient of one neuron of layer $l$ on the training input $x_i$ at time $t$: the signal that backpropagation carries into the neuron before the derivative of the activation.
> - $\Delta_i(t)$ — the derivative of the loss with respect to the prediction of $x_i$, with a minus sign.
> - $u^{(l)}$, $r^{(l)}$ — the centred Gaussian processes that drive the pre-activations and the pre-gradients of layer $l$.
> - $A^{(l)}$, $C^{(l)}$ — the response kernels of layer $l$: how the fields of one pass respond to the noise of the other.

```quote
As $N\to\infty$, the moment-generating function $Z$ is exponentially dominated by the saddle point of $S$. The equations that define this saddle point also define our DMFT. We thus identify the kernels that render $S$ locally stationary ($\delta S=0$). The most important equations are those which define $\{\Phi^{\ell},G^{\ell}\}$

$\displaystyle\frac{\delta S}{\delta\hat{\Phi}^{\ell}_{\mu\alpha}(t,s)}$
$\displaystyle={\Phi}_{\mu\alpha}^{\ell}(t,s)+\frac{1}{\mathcal{Z}}\frac{\delta\mathcal{Z}}{\delta\hat{\Phi}^{\ell}_{\mu\alpha}(t,s)}={\Phi}^{\ell}_{\mu\alpha}(t,s)-\left<\phi(h_{\mu}^{\ell}(t))\phi(h_{\alpha}^{\ell}(s))\right>=0,$

$\displaystyle\frac{\delta S}{\delta\hat{G}^{\ell}_{\mu\alpha}(t,s)}$
$\displaystyle=G_{\mu\alpha}^{\ell}(t,s)+\frac{1}{\mathcal{Z}}\frac{\delta\mathcal{Z}}{\delta\hat{G}_{\mu\alpha}^{\ell}(t,s)}=G^{\ell}_{\mu\alpha}(t,s)-\left<g_{\mu}^{\ell}(t)g_{\alpha}^{\ell}(s)\right>=0,$

(9)

where $\left<\right>$ denotes an average over the stochastic process induced by $\mathcal{Z}$, which is defined below

$\displaystyle\{u_{\mu}^{\ell}(t)\}_{\mu\in[P],t\in\mathbb{R}_{+}}\sim\mathcal{GP}(0,\bm{\Phi}^{\ell-1})\ ,\ \{r_{\mu}^{\ell}(t)\}_{\mu\in[P],t\in\mathbb{R}_{+}}\sim\mathcal{GP}(0,\bm{G}^{\ell+1}),$

$\displaystyle h_{\mu}^{\ell}(t)$
$\displaystyle=u_{\mu}^{\ell}(t)+\gamma_{0}\int_{0}^{t}ds\sum_{\alpha=1}^{P}\left[A_{\mu\alpha}^{\ell-1}(t,s)+\Delta_{\alpha}(s)\Phi^{\ell-1}_{\mu\alpha}(t,s)\right]z_{\alpha}^{\ell}(s)\dot{\phi}(h^{\ell}_{\alpha}(s)),$

$\displaystyle z_{\mu}^{\ell}(t)$
$\displaystyle=r_{\mu}^{\ell}(t)+\gamma_{0}\int_{0}^{t}ds\sum_{\alpha=1}^{P}\left[B^{\ell}_{\mu\alpha}(t,s)+\Delta_{\alpha}(s)G^{\ell+1}_{\mu\alpha}(t,s)\right]\phi(h_{\alpha}^{\ell}(s)),$

(10)

where we define base cases $\Phi^{0}_{\mu\alpha}(t,s)=K^{x}_{\mu\alpha}$ and $G^{L+1}_{\mu\alpha}(t,s)=1$, $A^{0}=B^{L}=0$. We see that the fields $\{h^{\ell},z^{\ell}\}$, which represent the single site preactivations and pre-gradients, are implicit functionals of the mean-zero Gaussian processes $\{u^{\ell},r^{\ell}\}$ which have covariances $\left<u^{\ell}_{\mu}(t)u^{\ell}_{\alpha}(s)\right>=\Phi^{\ell-1}_{\mu\alpha}(t,s)$ and $\left<r^{\ell}_{\mu}(t)r^{\ell}_{\alpha}(s)\right>=G^{\ell+1}_{\mu\alpha}(t,s)$. The other saddle point equations give $A_{\mu\alpha}^{\ell}(t,s)=\gamma_{0}^{-1}\left<\frac{\delta\phi(h^{\ell}_{\mu}(t))}{\delta r^{\ell}_{\alpha}(s)}\right>,B_{\mu\alpha}^{\ell}(t,s)=\gamma_{0}^{-1}\left<\frac{\delta g^{\ell+1}_{\mu}(t)}{\delta u^{\ell+1}_{\alpha}(s)}\right>$ which arise due to coupling between the feedforward and feedback signals. We note that, in the lazy limit $\gamma_{0}\to 0$, the fields approach Gaussian processes $h^{\ell}\to u^{\ell}$, $z^{\ell}\to r^{\ell}$. Lastly, the final saddle point equations $\frac{\delta S}{\delta\Phi^{\ell}}=0,\frac{\delta S}{\delta G^{\ell}}=0$ imply that $\hat{\Phi}^{\ell}=\hat{G}^{\ell}=0$. The full set of equations that define the DMFT are given in D.7.

```

## Derivation

In the source, Section 3 and Appendix D, by a path-integral argument that is not a proof. The gradient-flow dynamics defines a distribution over the weights at initialization, and the moment-generating functional of the pre-activations and pre-gradients is written as an integral over the initial weights (Section 3.1). The average over those weights is performed exactly, which leaves an integral over the kernels $\Phi$, $G$ and the response kernels $A$, $B$, with an exponent proportional to the width. As the width grows the integral is dominated by its saddle point, and the saddle-point conditions are the equations stated above (Section 3.2). The single-neuron process is what the saddle point leaves: each neuron sees the others only through the kernels.

## Remarks

- **What the equations say.** The kernels are not free: given the kernels, the distribution of the fields is determined, and given the fields, the kernels are their averages. The source solves the pair by alternating between the two, sampling the process and recomputing the kernels until they stop moving (Section 4; Appendix B, Algorithm 1).
- **The two ends.** At $\gamma_0 = 0$ the fields are the Gaussian processes themselves, $h^{(l)} = u^{(l)}$ and $z^{(l)} = r^{(l)}$, and the kernels do not move: this is the static neural tangent kernel limit. Increasing $\gamma_0$ adds the integrals, which is how the features move (Section 3.2; Section 5.2).
- **What is not assumed.** The source says the equations do not require any restriction on the structure of the input data, and hold for any Gram matrix of the inputs and any labels (Section 4.1). The loss enters only through $\Delta$, and the equations are written for a generic differentiable loss (Section 2, Eq. (3); Section 3.2).
- **The limit.** The number of training examples and the number of time steps stay of order one as the width grows, so the kernels are matrices of fixed size in the limit (Section 3; Section 7).
- **The paper's symbols.** The source writes the width as `N`, the example index as `\mu`, the number of training examples as `P`, the layer index as `\ell`, and the derivative of the activation as `\dot{\phi}`; this note uses $m$, $i$, $n$, $l$ and $\varphi'$. In the equations above, $h^{(l)}_i(t)$ and $z^{(l)}_i(t)$ are the entries of one neuron, and the vectors of [[Feature and gradient kernels]] have these entries.
