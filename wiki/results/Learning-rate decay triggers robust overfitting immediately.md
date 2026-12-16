---
type: result
summary: "On CIFAR-10, vanilla projected-gradient adversarial training shows robust overfitting immediately after any learning-rate decay and not at all until the end of training without decay."
rigor: empirical
provenance: published
source: "[[wang2023balance]]"
locator: "Section 1 and Figure 1(c)"
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]", "[[Cross-entropy loss]]"]
unreported: [initialization, regime]
shows: ["[[Robust overfitting (definition)]]"]
quantity: []
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
about: ["[[Robust overfitting]]"]
review: draft
---

On [[CIFAR-10]], train a pre-activation ResNet-18 by [[adversarial training]] on the [[Cross-entropy loss|cross-entropy loss]] against a ten-step [[projected gradient descent adversary]] in an $\ell_\infty$ ball of radius $8/255$, with stochastic gradient descent of momentum 0.9, weight decay $5 \times 10^{-4}$ and batch size 128 for up to 1,000 epochs. The source reports that if the learning rate is kept at 0.1 throughout training, [[Robust overfitting (definition)|robust overfitting]] does not occur until the end; but whenever the learning rate is decayed, robust overfitting happens immediately. In the source's baseline schedule the learning rate falls from 0.1 to 0.01 at epoch 100 and to 0.001 at epoch 150, and the controlled experiment varies the epoch of decay. The source also reports that a larger decay factor increases the degree of robust overfitting monotonically and interprets the onset as a break in the balance between the trainer and the attacker.

```quote
With a proper configuration of both players, AT can strike a balance during which model robustness hinges on a constant level. In comparison, we also notice that when one player (typically the trainer) changes its original strategy (e.g., decaying learning rate), the original balance of the game is broken and RO also occurs subsequently. We further verify this observation through a controlled experiment. As shown in Figure 1(c), if we do not perform LR decay, RO will not occur till the end; but whenever we perform LR decay, RO will immediately happen. This provides strong evidence showing that breaking the balance between minimax layers can cause robust overfitting.
```

## Method

The experiments use a pre-activation ResNet-18 on CIFAR-10 with a PGD-10 attack of step size $2/255$ and perturbation radius $8/255$, stochastic gradient descent with momentum 0.9, weight decay $5 \times 10^{-4}$ and batch size 128. For the comparison without decay the learning rate stays at 0.1 for the whole run; with decay it drops to 0.01 at epoch 100 and to 0.001 at epoch 150. The source varies the epoch of decay to show that robust overfitting follows each decay (Figure 1(c)) and varies the decay factor from 1 to 20 at epoch 100 (Figure 5(a)).

## Remarks

- The source's explanation is that the smaller learning rate gives the trainer more local fitting ability, so it memorizes non-robust features of the adversarial training examples and creates shortcuts for the test-time attacker ([[wang2023balance]], Sections 3.1 and 3.2).
- The source does not measure the margin of individual training examples; its predictor of onset is the learning-rate schedule.
- The source also reports that varying the attack strength from zero to $20/255$ gives an inverted-U curve in the degree of robust overfitting, peaking near $10/255$ ([[wang2023balance]], Section 3.3 and Figure 5(b)).
