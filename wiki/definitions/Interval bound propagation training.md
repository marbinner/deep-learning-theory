---
type: definition
kind: procedure
summary: "Training a network by minimizing a mixture of the clean cross-entropy loss and the cross-entropy of the worst-case logits from interval bound propagation, with a curriculum on the perturbation radius."
axis: algorithm
source: "[[gowal2019effectiveness]]"
locator: "Section 3, Eq. (12) and Training procedure"
uses: ["[[Interval bound propagation]]", "[[Cross-entropy loss]]"]
review: draft
---

In **interval bound propagation training**, a network is trained by gradient-based minimization of a loss that mixes the cross-entropy on the clean logits with the cross-entropy on the worst-case logits computed from the bounds of [[Interval bound propagation]]. For a true label $y$ and output logits $z^{(L)}$, let $\hat z^{(L)}$ have coordinate $\overline{z}^{(L)}_k$ for every class $k \ne y$ and coordinate $\underline{z}^{(L)}_y$ for the true class. The loss is

$$L = \kappa \, \ell\bigl(z^{(L)}, y\bigr) + (1-\kappa) \, \ell\bigl(\hat z^{(L)}, y\bigr),$$

where $\ell$ is the [[Cross-entropy loss|cross-entropy loss]] and $\kappa$ is the weight of the clean-fit term. Training follows a curriculum: it starts at perturbation radius $\varepsilon = 0$ and raises $\varepsilon$ to a training radius, while $\kappa$ starts at $1$ and is lowered during training, so that the network first fits the data and then adapts its bounds to a larger perturbation radius.

> [!notation]
> - $\kappa$ — the weight of the clean cross-entropy term in the training loss.
> - $\hat z^{(L)}$ — the worst-case logit vector built from the propagated bounds, with the true class at its lower bound and every other class at its upper bound.

```quote
We can then formulate our training loss as

$$L=\kappa\underbrace{\ell(z_{K},y_{\textrm{true}})}_{L_{\textrm{fit}}}+(1-\kappa)\underbrace{\ell(\hat{z}_{K}(\epsilon),y_{\textrm{true}})}_{L_{\textrm{spec}}}$$

(12)

where $\ell$ is the cross-entropy loss and $\kappa$ is a hyperparameter that governs the relative weight of satisfying the specification ($L_{\textrm{spec}}$) versus fitting the data ($L_{\textrm{fit}}$).
If $\epsilon=0$ then $z_{K}=\hat{z}_{K}(\epsilon)$, and thus (12) becomes equivalent to a standard classification loss.

#### Training procedure.

To stabilize the training process and get a good trade-off between nominal and verified accuracy under adversarial perturbation, we create a learning curriculum by scheduling the values of $\kappa$ and $\epsilon$:

[...] $\kappa$ controls the relative weight of satisfying the specification versus fitting the data. Hence, we found that starting with $\kappa=1$ and slowly reducing it throughout training helps get more balanced models with higher nominal accuracy.
[...] More importantly, we found that starting with $\epsilon=0$ and slowly raising it up to a target perturbation radius $\epsilon_{\textrm{train}}$ is necessary.
```

## Remarks

- The source writes the network output as $z_K$ with $K$ layers, the true label as $y_{\mathrm{true}}$, and the loss as $L$; this note writes $z^{(L)}$ for the logits, $y$ for the true label, and keeps $\ell$ for the cross-entropy loss of the wiki's notation.
- The training loss requires only the propagated bounds, so it can be computed at the cost of two additional forward passes through the network, as the source notes. The optimizer, learning rates and batch sizes of the source's experiments are not part of the definition: they are details of the experiments that the source reports in its Appendix A.
