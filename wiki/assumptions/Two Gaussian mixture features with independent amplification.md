---
type: assumption
summary: The data are a class-conditional Gaussian over two latent features with means that grow with the class and a fixed correlation, embedded into the input space by independent amplifications of the two features.
axis: data
source: "[[herrmann2024foundations]]"
locator: "Section 3, Generative procedure for synthetic datasets"
review: draft
---

The data of the generative framework are built from two latent features $z = (z_{\mathrm{s}}, z_{\mathrm{c}})$ drawn from a class-conditional Gaussian,

$$z \mid y \sim \mathcal{N}\left(\begin{bmatrix} y\,\mu_{\mathrm{s}} \\ y\,\mu_{\mathrm{c}} \end{bmatrix}, \begin{bmatrix} 1 & \sigma_{\mathrm{sc}} \\ \sigma_{\mathrm{sc}} & 1 \end{bmatrix}\right), \qquad |\sigma_{\mathrm{sc}}| < 1,$$

with class $y \in \{-1, +1\}$ equally likely, and embedded into the input space $\mathbb{R}^d$ by amplification: each feature is scaled and placed along its own random unit direction, $x = \alpha_{\mathrm{s}} z_{\mathrm{s}} v_{\mathrm{s}} + \alpha_{\mathrm{c}} z_{\mathrm{c}} v_{\mathrm{c}}$, with $v_{\mathrm{s}}, v_{\mathrm{c}}$ independent random unit vectors. The amplifications $\alpha_i$ are the factor that manipulates [[Availability of a feature (definition)]], and the means $\mu_i$ set the [[Predictivity of a feature (definition)]] through $\mu_i = \sqrt{2}\,\mathrm{erf}^{-1}(2\rho_i - 1)$. The label is the component of $z$ that the two classes separate on: in the experiments $y$ is the sign of the class-conditional mean, and the shortcut feature is the one with the larger amplification.

```quote
The procedure draws $\boldsymbol{z}$ from a multivariate Gaussian conditioned on class, [...] To complete the data generative process, we combine embeddings by summation: $\boldsymbol{x}=\boldsymbol{e}^{\prime}_{s}+\boldsymbol{e}^{\prime}_{c}$.
```

> [!notation]
> - $\mu_{\mathrm{s}}, \mu_{\mathrm{c}}$ — the class-conditional means of the shortcut and core features; positive, and set by the predictivities of the features through $\mu_i = \sqrt{2}\,\mathrm{erf}^{-1}(2\rho_i - 1)$.
> - $\sigma_{\mathrm{sc}}$ — the correlation between the two latent features $z_{\mathrm{s}}$ and $z_{\mathrm{c}}$.
> - $\alpha_{\mathrm{s}}, \alpha_{\mathrm{c}}$ — the amplifications of the two features.
> - $v_{\mathrm{s}}, v_{\mathrm{c}}$ — the feature-specific random unit directions along which the embeddings lie; the source writes $\boldsymbol{w}_i$ for them, which the wiki reserves for a weight vector, so the prose reads $v_i$.
> - $v$ — a random unit direction in the input space, as in $v_{\mathrm{s}}$ and $v_{\mathrm{c}}$.
> - $\mathrm{s}$ — the shortcut: the label of the latent feature that may be the shortcut.
> - $\mathrm{c}$ — the core: the label of the latent feature that determines the class.

## Remarks

- The correlation $\sigma_{\mathrm{sc}}$ is what makes some reliance on the shortcut feature Bayes optimal: with $\sigma_{\mathrm{sc}} > 0$ the two features carry overlapping information, and the [[Shortcut bias (definition)]] measures the model's reliance relative to the optimal classifier that uses both.
- The framework is a model of availability, not a measurement of it: the amplification and the nesting are manipulations the experimenter makes, and the source tests its hypotheses about them against model behaviour rather than measuring availability in natural data.
- [[A deeper and more nonlinear network over-relies on the more available feature]], [[A linear network is unbiased to feature availability]] and [[A one-hidden-layer ReLU network is biased toward the more available feature]] state their results under this condition; the amplification $a_i$ of the theory section is the same $\alpha_i$ of the generative section, written in the two-dimensional latent space.