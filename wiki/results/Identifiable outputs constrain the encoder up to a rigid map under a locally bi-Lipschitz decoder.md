---
type: result
summary: "When a model's end-to-end output is identifiable in the population limit and its decoder is locally bi-Lipschitz, two minimizers' encoders differ by a rigid transformation up to a bound proportional to the decoder distortion."
rigor: proved
kind: theorem
provenance: published
source: "[[nelson2026statistical]]"
locator: "Section 3.1, Theorem 1; Appendix A.3.2"
assumes: ["[[End-to-end outputs are statistically identifiable in the limit]]", "[[Decoder is a smooth locally bi-Lipschitz diffeomorphism]]", "[[Encoder latent support is convex]]", "[[Infinite amounts of training data]]"]
independent-of: [target, initialization, algorithm]
about: ["[[Identifiability at finite sample size]]"]
review: draft
---

Let a model on a data distribution have encoder $e_\theta$, decoder $g_\theta$, end-to-end function $g_\theta\circ e_\theta$, and parameters chosen to minimize an expected loss on that distribution [[Infinite amounts of training data|in the population limit]]. Suppose that [[End-to-end outputs are statistically identifiable in the limit|the end-to-end outputs are statistically identifiable in the limit]], that [[Decoder is a smooth locally bi-Lipschitz diffeomorphism|the decoder is a smooth diffeomorphism with local bi-Lipschitz bound $1+\kappa$]], and that [[Encoder latent support is convex|the pushforward of the data distribution through the encoder has convex support]]. Then the encoder is [[Statistical near-identifiability in the limit|statistically $\varepsilon$-nearly identifiable in the limit]] up to rigid transformations: for every two minimizers $\theta$ and $\theta'$ of the expected loss, there is a rigid transformation $T$ such that

$$\sup_x \lVert e_\theta(x) - T(e_{\theta'}(x))\rVert \le \varepsilon = c\sqrt{2\kappa+\kappa^2}\,\Delta,$$

where $c$ depends only on the dimension of the representation and $\Delta$ is the diameter of the representation support on the data distribution.

> [!notation]
> - $e_\theta$ — the encoder: the map from input to representation at parameters $\theta$.
> - $g_\theta$ — the decoder: the map from representation to model output at parameters $\theta$.
> - $T$ — a rigid transformation of the representation space: a composition of a rotation, a reflection and a translation.
> - $\kappa$ — the excess of the decoder's local bi-Lipschitz constant over one.
> - $\Delta$ — the diameter of the representation support on the data distribution.
> - $c$ — a constant depending only on the dimension of the representation.
> - $\varepsilon$ — the resulting bound on the distance between the two encoders.

```quote
Let $\mathbf{P}(x)$ be a data distribution, and let $\mathcal{M}$ be a model with a parameter space $\Theta$ and loss function $\mathcal{L}_{\theta}$. Let $F:\theta\mapsto f_{\theta}$, $G:\theta\mapsto g_{\theta}$ and $H:\theta\mapsto g_{\theta}\circ f_{\theta}$. Then, if $(\mathbf{P},\Theta,\mathcal{L}_{\theta},H)$ is statistically identifiable in the limit, then $(\mathbf{P},\Theta,\mathcal{L}_{\theta},F)$ is statistically $\epsilon$-nearly identifiable in the limit up to $\mathcal{H}_{\text{rigid}}$ for $\epsilon=c_{D}\sqrt{2L+L^{2}}\Delta$ where $1+L$ is a local bi-Lipschitz constant bound for $g_{\theta}$, and $c_{D}$ and $\Delta$ are constants independent of the model (and $L$).
```

## Proof

The source proves the theorem in Appendix A.3.2. Identifiability of the end-to-end output makes the transition between the two representation spaces a smooth bi-Lipschitz map; on a convex support its distortion is bounded, and the near-isometry approximation theorem of Alestalo et al. gives a rigid transformation within a bound proportional to $\sqrt{2\kappa+\kappa^2}\Delta$.

## Remarks

- The theorem compares minimizers of the expected loss on the data distribution. It gives no bound on how far the encoders of two networks trained on a finite sample can be, or on how the transformed output behaves on unseen inputs.
- The rigid transformation has no conditioning parameter to bound: it is a rotation, reflection and translation, and the hypothesis controls its deviation from the other encoder through the decoder's local bi-Lipschitz constant.
