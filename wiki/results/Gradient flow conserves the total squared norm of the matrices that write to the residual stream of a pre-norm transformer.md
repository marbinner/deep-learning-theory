---
type: result
summary: "In a transformer that normalizes its residual stream before every read and has an untied output layer, gradient flow keeps the summed squared norm of all weights that write to the stream. Blocks and embeddings only trade norm."
rigor: proved
kind: proposition
provenance: original
author: "Unpublished manuscript \"Seven laws of learning dynamics\"; proofs written out by Claude Opus 5.6"
date: "2026-12-25"
assumes: ["[[Normalization of the residual stream before every read]]", "[[Gradient flow (definition)]]"]
uses: ["[[Residual stream]]", "[[Conserved quantity]]", "[[Weight decay (definition)]]"]
about: ["[[Balancedness and conservation laws]]", "[[Normalization layers]]", "[[Symmetries of the loss landscape]]"]
architectures: ["[[Transformers]]"]
independent-of: [data, target, initialization, regime, objective]
review: draft
---

**Setting.** A transformer [[Normalization of the residual stream before every read|normalizes its residual stream before every read]]. Let $\theta_{\mathrm{w}}$ be all parameters that write to the [[Residual stream|residual stream]]: the token embeddings, position embeddings that are added to them, the output matrix of each attention layer, the output matrix of each feed-forward block, and biases of these outputs. The remaining parameters are $\theta_{\mathrm{r}}$. The training loss $\mathcal{L}(\theta_{\mathrm{w}},\theta_{\mathrm{r}})$ is any differentiable function of the outputs of the network.

**Proposition.** Let the training set and the start be arbitrary. The statements hold for as long as every normalization reads a vector that it can normalize: one that is not zero and, for layer normalization, one whose coordinates are not all equal.

1. Under [[Gradient flow (definition)|gradient flow]] $\lVert\theta_{\mathrm{w}}\rVert^2$ is constant. What the writes of one block gain in squared norm, the other blocks and the embeddings lose.
2. With [[Weight decay (definition)|weight decay]] of strength $\lambda$ on all writing parameters, $\dot\theta_{\mathrm{w}}=-\nabla_{\theta_{\mathrm{w}}}\mathcal{L}-\lambda\theta_{\mathrm{w}}$, one has $\lVert\theta_{\mathrm{w}}(t)\rVert^2=\mathrm{e}^{-2\lambda t}\,\lVert\theta_{\mathrm{w}}(0)\rVert^2$, whatever the data.
3. A step of stochastic gradient descent with the learning rate $\eta$ and the gradient $g_{\mathrm{w}}$ in the writing parameters, from $\theta_{\mathrm{w}}$ to $\theta_{\mathrm{w}}^+$, gives

$$\lVert\theta_{\mathrm{w}}^{+}\rVert^2=(1-\eta\lambda)^2\lVert\theta_{\mathrm{w}}\rVert^2+\eta^2\lVert g_{\mathrm{w}}\rVert^2 .$$

> [!notation]
> - $\theta_{\mathrm{w}}$ — the parameters that write to the residual stream. With a plus sign it is what they are after one step.
> - $\theta_{\mathrm{r}}$ — all other parameters.
> - $g_{\mathrm{w}}$ — the gradient of the loss of a batch in the writing parameters.

## Proof

**The outputs do not change if all writes are scaled together.** Multiply $\theta_{\mathrm{w}}$ by a number $s>0$. The embeddings are the first content of the residual stream, so this is multiplied by $s$. Suppose that the stream before some block is multiplied by $s$ at every token position. The block reads it through a normalization, so it computes the same as before up to its output matrix. This matrix and the bias of the output are multiplied by $s$, hence so is what the block adds, and also the stream after the block. By induction the stream before the last normalization is multiplied by $s$, and the outputs are unchanged:

$$\mathcal{L}(s\,\theta_{\mathrm{w}},\theta_{\mathrm{r}})=\mathcal{L}(\theta_{\mathrm{w}},\theta_{\mathrm{r}})\qquad\text{for all }s>0 .$$

The derivative in $s$ at $s=1$ is

$$\langle\theta_{\mathrm{w}},\nabla_{\theta_{\mathrm{w}}}\mathcal{L}\rangle=0 .\tag{1}$$

**The three parts.** Along the flow with weight decay, $\frac{\mathrm{d}}{\mathrm{d}t}\lVert\theta_{\mathrm{w}}\rVert^2=2\langle\theta_{\mathrm{w}},-\nabla_{\theta_{\mathrm{w}}}\mathcal{L}-\lambda\theta_{\mathrm{w}}\rangle=-2\lambda\lVert\theta_{\mathrm{w}}\rVert^2$. This is part 2, and part 1 is $\lambda=0$. For part 3, (1) holds for the loss of every batch, so in $\lVert(1-\eta\lambda)\theta_{\mathrm{w}}-\eta g_{\mathrm{w}}\rVert^2$ the mixed term is zero. $\blacksquare$

> [!notation]
> - $s$ — a positive factor by which all writing parameters are multiplied.

## Remarks

- **One law across all blocks.** Inside one attention layer or one feed-forward block, conserved quantities come from symmetries of that block, and [[Feed-forward blocks with GELU or SiLU units have no conservation law|feed-forward blocks with GELU or SiLU units have none]]. This law needs no property of the inside of a block. It ties the output matrices of all blocks and the embeddings to each other, whatever the activation is and whatever the attention computes.
- **Trading.** The inner products of single blocks with their gradients are in general not zero, only the sum over all writes is. So the squared norm of the writes of one block can grow only if that of other writes shrinks. This is about the norm of the weights and not about how much a block contributes: what it writes also depends on the weights that read, and these are not in the sum. A larger common scale of all writes at the start changes nothing in the function, but it slows the change of all of them alike, as the gradient in $\theta_{\mathrm{w}}$ is divided by the scale: the [[Effective learning rate of scale-invariant networks|effective learning rate]] of the writes is $\eta/\lVert\theta_{\mathrm{w}}\rVert^2$, one number for all of them together.
- **How long it holds.** A start without zero vectors is not enough. In a small example a token embedding shrank to zero in finite time. There the loss has no gradient and the flow ends. Up to that time the law is exact.
- **Where it fails.** If the token embedding is also the output matrix of the network, scaling it multiplies the logits, and the law does not hold. It does not hold either if a fixed position encoding is added to the stream, since this write cannot be scaled. The small constant in the denominator of the normalization breaks it slightly, as long as this constant is small against the mean square of the stream. With momentum or Adam the gradient is still orthogonal to $\theta_{\mathrm{w}}$, but the step is not, and part 3 fails.
- **Where it comes from.** The statement is part of Law 3 of *Seven laws of learning dynamics*, an unpublished manuscript that was given to this wiki on 25 December 2026. It comes with proofs in Lean 4, which were not compiled here. The proof above was written for this page, and (1) was checked on small transformers with two blocks.
- **What was known.** Both halves are known, and the step from one to the other is short. That a joint scale symmetry of a group of weights makes gradient flow conserve their norm, and what weight decay and finite steps do to it, is in [[kunin2021neural]] (Theorem 1 and Eqs. (12) and (21)), with batch normalization as the example. That all writes to the residual stream can be scaled together is Section 2.1 of [[li2026scaling]], who use it to align trained models. [[li2020exponential]] show in Appendix C that whole residual networks with ReLU units and normalization can be scale invariant in all their trained weights together, if the layer after the last normalization is held fixed. We did not find the conserved norm of the writes stated.
