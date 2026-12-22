---
type: result
summary: Without regularization, a factor on the logits shifts when a two-hidden-layer network overfits, but no value tried makes it generalize late, under squared loss or cross-entropy.
rigor: empirical
provenance: published
source: "[[prieto2025grokking]]"
locator: "Appendix D.2, Figure 13; Section 5.2"
assumes: ["[[No explicit regularization]]", "[[Squared loss]]", "[[Cross-entropy loss]]"]
unreported: [data, target, initialization, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
excludes: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

Let the logits of a [[Multilayer perceptron|fully connected network]] with two hidden layers be multiplied by a constant factor, the output scale, and train the network without regularization, under the squared loss or under the cross-entropy loss. With either loss the network does not generalize when the factor is one. The factor changes the time at which the network overfits, and no value that the authors tried leads to [[Grokking]].

```quote
We highlight in Fig. 13 that this is true for cases where generalization happens even without changing the scale of the logits ($\alpha=1$). However, in most cases when using deeper networks or cross-entropy loss, models do not generalize by default without regularization and we are unable to induce grokking for any value of $\alpha$. [...] However, in deeper networks (b) or networks with CE loss and no regularization (c), $\alpha$ can control the time of over-fitting, but no value of $\alpha$ is enough to trigger grokking.
```

## Method

The authors vary the factor for three networks: one hidden layer with the squared loss, and two hidden layers with the squared loss and with the cross-entropy loss (Figure 13). For this figure they do not state the task, the optimizer, the values of the factor, the initialization or the number of steps. They say only that the runs with the squared loss use the settings in which earlier papers, among them [[kumar2023grokking]] and [[lyu2023dichotomy]], saw grokking without regularization (Section 5.2). The outcome is read from curves that end at a finite number of steps, so the result does not exclude generalization after longer training.

## Remarks

- The text says "in most cases" for deeper networks and for the cross-entropy loss. The result is therefore stated for the networks of the figure and not for all deeper networks.
- The network with one hidden layer generalizes already when the factor is one, and there the factor changes the delay. The authors conclude that the output scale moves the delay only in networks that generalize anyway. [[Output scale controls grokking on MNIST and a one-layer transformer]] fits this for the transformer, which was trained with weight decay.
- The result does not contradict [[Grokking arises when a network first fits in the lazy regime and leaves it late]]. That explanation asks for a network that can generalize eventually, and these networks do not generalize at any scale.
- The authors attribute the failure under cross-entropy to growing logits and the rounding errors they lead to (Section 5.2), but this figure measures neither. They give no reason for the failure of two hidden layers under the squared loss, so the result is not listed as support for [[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]].
- The source writes the factor as `α`.
