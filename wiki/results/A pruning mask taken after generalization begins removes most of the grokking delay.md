---
type: result
summary: A magnitude-pruning mask taken from a grokking network after generalization has begun, trained from the initialization, removes most of the grokking delay on modular addition and other small tasks.
rigor: empirical
provenance: published
source: "[[minegishi2023bridging]]"
locator: "Sections 3.1, 3.2 and Figures 2 to 4"
assumes: ["[[Modular addition task]]", "[[Trained with AdamW and an explicit weight decay]]", "[[Cross-entropy loss]]"]
uses: ["[[Iterative magnitude pruning]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
shows: ["[[Grokking]]"]
unreported: [regime]
supports: ["[[Delayed generalization is due to the late discovery of a good subnetwork]]"]
about: ["[[Compression of a learned algorithm]]", "[[Grokking]]"]
review: draft
---

On a [[Modular addition task]] with the prime modulus 67, 40% of the pairs in the training set, a network trained with [[AdamW]] and an explicit weight decay, a [[Iterative magnitude pruning|magnitude-pruning]] mask taken from the trained network at a step after test accuracy has begun to rise — the source's `grokked tickets`, at its default setup after 25k epochs — and the subnetwork trained from the initialization reaches generalization much sooner than the dense model does: the ratio $t_{\mathrm{gen}}/t_{\mathrm{mem}}$ of the step at which test accuracy passes 95% to the step at which training accuracy passes it falls, and at a pruning rate of 0.7 the ratio is smallest, while the step $t_{\mathrm{mem}}$ itself is delayed, so the ticket speeds up the transition from memorization to generalization rather than the whole training process. Masks taken before generalization begins (`non-grokked tickets`, before 25k epochs) do not fully generalize; their test accuracy matches the base model's. The effect appears on modular addition with an MLP and with a one-layer single-head transformer without layer norm, and on other modular operations, polynomial regression and sparse parity ([[minegishi2023bridging]], Figure 2).

> [!notation]
> - $t_{\mathrm{mem}}$ — the training step at which the training accuracy first exceeds 95%.
> - $t_{\mathrm{gen}}$ — the training step at which the test accuracy first exceeds 95%.
> - $\tau_{\mathrm{grok}}$ — the ratio $t_{\mathrm{gen}}/t_{\mathrm{mem}}$, the measure of the delay the source uses.
> - $\kappa$ — the scale of the dense model's normal initialization: the source writes $\theta_0 \sim \mathcal{N}(0, \kappa/\sqrt{d_{\mathrm{in}}})$ with $\kappa = 1$ unless stated (Section 3.1).

```quote
The lottery tickets obtained before 25k epochs (non-grokked tickets) do not fully generalize. Additionally, this generalization ability corresponds to the test accuracy of the base model. The lottery tickets obtained after 25k epochs (grokked tickets) reduced delayed generalization. [...] When the pruning rate is 0.7, $\tau_{\text{grok}}$ reaches its minimum, indicating that grokked ticket significantly reduce delayed generalization. Note that, as shown in Figure 3-(b), the $t_{\text{mem}}$ is delayed when using a higher pruning rate, meaning that the grokked ticket are not simply accelerating the entire learning process but specifically speeding up the transition from memorization to generalization.
```

## Method

The source trains the dense model on the modular addition dataset with the prime modulus 67 and all pairs with $a \ge b$ (2,211 equations), split 40% train and 60% test following Liu et al. (2022), with an MLP of embedding dimension 500 and 48 hidden units ([[minegishi2023bridging]], Section 3.1), and separately with the one-layer single-head transformer of Appendix B.2. At a chosen epoch $t$ it prunes a fraction $k$ of the weights by magnitude (default $k = 0.6$), resets the survivors to their initialization, and trains the subnetwork; $t_{\mathrm{mem}}$ and $t_{\mathrm{gen}}$ are the first steps at which training and test accuracy exceed 95% following Kumar et al. (2024), and $\tau_{\mathrm{grok}} = t_{\mathrm{gen}}/t_{\mathrm{mem}}$ measures the delay. Figure 3 plots $\tau_{\mathrm{grok}}$ and the training accuracy against the pruning rate; Figure 4 varies the epoch at which the mask is taken (every 2k epochs, Figure 4-(a)) and the pruning rate for grokked tickets (every 0.2, Figure 4-(b), with 0.1, 0.3, 0.5 and 0.7 named as accelerating generalization and 0.9 as too large to generalize).

## Remarks

- The result is about the timing of generalization on the task's own test set: the source does not measure accuracy on inputs of any length beyond the task's pairs, so it says nothing directly about [[Length generalization (definition)|length generalization]]. It is evidence for the page's question from the other side: a mask that preserves the task's function can be found after the generalizing solution is reached, and pruning at that point removes most of the delay.
- The source's criterion for `grokked tickets` is that the mask is taken at a step $t \ge t_{\mathrm{gen}}$ of the dense model's training (Section 3.1); the 25k-epoch boundary of the mask timings in Figure 4 is the paper's own, and the paper does not say where $t_{\mathrm{gen}}$ falls at the default setup.
- The mask is taken from the network that is already generalizing, so the statement is not about finding a compressible subnetwork before training; whether a mask can be chosen from the trained network before generalization begins and still preserve accuracy at longer lengths is the page's question.
- The initialization of the subnetwork is the dense network's own initialization, reset by the mask; that is a normal distribution which the source writes as `N(0, κ/√d_in)`, with `κ = 1` unless stated, without saying whether the second argument is the variance or the standard deviation (Section 3.1).