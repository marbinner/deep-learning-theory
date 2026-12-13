---
type: definition
kind: procedure
family: regularizer
summary: "Replaces the sum of the two branches of a multi-branch residual block by their random affine combination, with new random weights before each forward and each backward pass."
axis: algorithm
source: "[[gastaldi2017shake]]"
locator: "Section 1.2, Eq. (2); Section 1.3"
penalizes: "the parallel branches of a multi-branch network: each branch is scaled by a random weight, drawn again before every forward and backward pass, so each branch carries only a random part of the signal"
stochastic: yes
review: draft
---

**Shake-Shake regularization** replaces the standard summation of the parallel branches of a multi-branch network by their stochastic affine combination, with a new random weight drawn before every forward pass and again before every backward pass. On a block with two [[Residual connection|residual branches]], with input $h_{i}$ and output $h_{i+1}$, the residual function $F$ of [[Residual connection]] applied to the weights $V_{i}^{(1)}$ and $V_{i}^{(2)}$ of the two branches, and $\alpha_{i}$ drawn uniformly from the unit interval, the block computes during training

$$h_{i+1} = h_{i} + \alpha_{i} F(h_{i}; V_{i}^{(1)}) + (1 - \alpha_{i}) F(h_{i}; V_{i}^{(2)}),$$

so that the two branches are scaled down instead of dropped, as in drop-path; at test time every $\alpha_{i}$ is set to the expected value $0.5$ (Sections 1.2, 1.3 of [[gastaldi2017shake]]). Every coefficient is overwritten with new random numbers before each forward pass and again before each backward pass, which the source calls the key to making the method work: the weights of the forward pass and those of the backward pass are independent, and the update of each branch is its gradient under a weight that was drawn for it alone. Applied at the image level, one scalar is drawn per image of the mini-batch and per block, instead of one per block for the whole mini-batch (Section 2.1.2); in its experiments the source reaches 2.86% test error on [[CIFAR-10]] with a 26 2x96d Shake-Shake-Image model and 15.85% on [[CIFAR-100]] with a 29 2x4x64d ResNeXt under shake-even regularization, the variant that sets the backward-pass coefficients to 0.5 (Sections 2.1, 2.2).

```quote
Proposed modification: If $\alpha_{i}$ is a random variable following a uniform distribution between 0 and 1, then during training: [...] Following the same logic as for dropout, all $\alpha_{i}$ are set to the expected value of 0.5 at test time. [...] As shown in Figure 1, all scaling coefficients are overwritten with new random numbers before each forward pass. The key to making this work is to repeat this coefficient update operation before each backward pass. This results in a stochastic blend of forward and backward flows during training.
```

> [!notation]
> - $h_{i}$ — the activation at the input of residual block $i$: the tensor the block receives; $h_{i+1}$ is its output. The source writes them `$x_{i}$` and `$x_{i+1}$`; this note writes $h$, as [[Stochastic depth]] does, because $x$ is an input of the data in this wiki.
> - $V_{i}^{(1)}$ — the weights of the two residual branches of block $i$, the source writes `$\mathcal{W}_{i}^{(1)}$` and `$\mathcal{W}_{i}^{(2)}$` and this note writes $V$, because $W$ is the weight matrix of a layer in this wiki.
> - $\alpha_{i}$ — the mixing weight of block $i$: drawn uniformly from the unit interval, it scales the first branch and $1-\alpha_{i}$ the second; at the image level one is drawn for each image of the mini-batch, written $\alpha_{i,j}$ in the source.
> - $\beta_{i,j}$ — the coefficient of the backward pass of the source's Section 4, for image $j$ of block $i$; in the method as defined it is drawn independently of $\alpha_{i,j}$.

## Remarks

- The source writes the block as a 2-branch pre-activation residual block with the two residual units added to the input (its Eq. (1)); its section title says "3-branch ResNets" and its abstract says "Applied to 3-branch residual networks", while every equation and every model of the paper has 2 branches, which its own tables name "2 residual branches". The formula above follows the equations.
- The source names the backward-pass rules "Shake", "Even" and "Keep": "Shake" overwrites all scaling coefficients with new random numbers before the pass, "Even" sets them to $0.5$ before the pass, and "Keep" keeps for the backward pass the coefficients of the forward pass; "Batch" and "Image" say whether one coefficient serves the whole mini-batch or each image has its own (Section 2.1.2). The 15.85% model of Table 2 is S-E-I: shake in the forward pass, all coefficients set to $0.5$ in the backward pass, at the image level.
- The source relates the method to drop-path, under which branches are dropped entirely, and to the dropout variants shakeout and whiteout, which multiply a tensor element-wise by a noise tensor: shake-shake multiplies the whole branch by one scalar $\alpha_{i}$ or $1-\alpha_{i}$ (Section 1.2). It reads the method as an extension of adding gradient noise, where the noise is replaced by a form of gradient augmentation (Section 1.3).
- The source tries four rules for the backward pass — shaking, keeping the forward coefficients, fixing them at $0.5$, or a mixture of the two — at the batch level and at the image level (Section 2.1.2, Table 1); on CIFAR-10 the best results come from shaking in both passes at the image level, while on CIFAR-100, at the smaller batch size the source uses there, shaking in the forward pass and fixing at $0.5$ in the backward is slightly better (Section 2.2, Table 2). The variant in which the backward pass keeps the coefficients of the forward pass ("Shake-Keep") does not have a strong effect (Section 2.1.2).
- Section 4 of the source studies how far the backward coefficient is from the forward one and finds that the further away it is, the stronger the regularization effect, with a jump in strength when $0.5$ is crossed; it states these as insights rather than results (Section 4).
- The source reports that the correlation between the output tensors of the two branches is reduced by the regularization, which it reads as support for the assumption that the regularization forces the branches to learn something different (Section 3); it also works on architectures without skip connections, and without Batch Normalization at a narrowed interval for the coefficient, where the same coefficients make the model diverge (Section 5). It states no theorem, and its conclusion leaves the exact dynamics open (Section 6).
- The procedure changes what a training pass computes and adds no term to the loss, so its axis is `algorithm`, as for [[DropConnect]], [[Dropout (definition)]] and [[Stochastic depth]], although `new` writes `objective` for an entry of this family.
