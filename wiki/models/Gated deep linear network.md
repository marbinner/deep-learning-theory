---
type: model
summary: "A deep linear network whose pathways are multiplied by fixed input-dependent gates shared across all neurons, so it is nonlinear in its input and admits a finite-width Bayesian kernel theory."
home: "[[Model systems]]"
prerequisites: ["[[Deep linear network (definition)]]", "[[Bayesian feature learning at finite width]]"]
frameworks: ["[[Bayesian deep learning]]"]
explains: []
review: draft
---

> [!claim]
> A globally gated deep linear network keeps the layers linear and the weights learnable, but multiplies every dendritic branch by a fixed input-dependent gate shared across all neurons; this makes the network nonlinear in its input and open to feature selection while its effective-input count and its finite-width Bayesian posterior remain analytically tractable through kernel shape renormalization.

A **gated deep linear network** is the model introduced by [[li2022globally]] as a tractable nonlinear network: its nonlinearity in the input comes from the fixed input-dependent gates, while the multiplicative coupling of the learned weights across layers makes learning highly nonlinear; its output is linear in an effective input whose coordinates are products of gates times input coordinates. The gates are shared across all neurons and layers, so the architecture separates a nonlinear but unlearned gating part from the learned linear processing motifs. This separation gives the network a finite effective-input description and a solvable finite-width Bayesian theory, and the source uses it to study width-dependent generalization, feature selection, the flattening of kernels with depth, and learning multiple tasks.

## Definition

![[Gated deep linear network (definition)]]

The effective-input view follows from the definition: expanding the recursion of Eq. (1) writes the output as a linear combination of products of the gates times the input coordinates, with effective weights that are functions of the branching weights and readout. That expansion gives the memory capacity; the Gaussian-process kernel is obtained separately by averaging the weight-dependent kernel over Gaussian weights (Section 2).

## Why theory uses it

- **Nonlinear in the input, multiplicative in the weights.** Given the input, the gates are fixed numbers, and the output is linear in the effective input but not jointly linear in the branching weights, since weights at different layers multiply; because the gates depend on the input, the function class is nonlinear. Unlike a deep linear network, whose composite map is a single matrix, the product of gates with hidden activations makes the model sensitive to input-dependent features.
- **Solvable at finite width.** The Bayesian posterior with a Gaussian prior and squared-error likelihood can be integrated layer by layer. In the finite-width thermodynamic limit the weight integration produces an order parameter matrix per hidden layer, and the predictor statistics are kernels renormalized in shape by those matrices. This extends the scalar kernel renormalization of deep linear networks to a matrix that mixes gating branches and changes the shape of the kernel.
- **Shared gates keep the number of order parameters small.** Sharing one set of $M$ gates across all neurons and layers makes the effective input dimension a binomial coefficient and keeps the one-hidden-layer order parameter matrix of size $M\times M$. The price is that the matrices grow exponentially with depth.
- **A laboratory for nonlinear phenomena.** Because the gates are fixed, changes in the learned weights still change how the gates act on hidden activations. The source uses this to study feature selection with localized gates, the effect of regularization strength, the dependence on the number of gates, and interference between tasks when gates are bottom-up or top-down.

## What it reproduces

The architecture has a combinatorial memory capacity: its output is linear in gated effective inputs, and once the hidden width is much larger than the number of gate combinations the maximum number of exactly fitted examples is the dimension of that effective input space.

![[The memory capacity of a gated deep linear network is the number of its effective inputs]]

In the Bayesian setting, the finite-width posterior is not the Gaussian-process kernel of the infinite-width limit. Integrating the hidden weights gives a renormalized kernel in which an $M\times M$ order parameter matrix sits between the gate vectors; for $M>1$ the matrix changes the shape of the kernel, not only its amplitude.

![[Kernel shape renormalization in a finite-width globally gated deep linear network]]

The order parameter matrix has a direct interpretation as the posterior-averaged readout-weight Gram matrix across gating branches. This is the mechanism by which finite width can reweight gating units according to the task, while the infinite-width Gaussian-process limit weights all branches equally.

![[The renormalization matrix of a globally gated deep linear network is its posterior readout covariance]]

Depth adds one order parameter matrix per hidden layer. In the deep network the renormalized kernel is reported to shrink to zero with depth more slowly than the Gaussian-process kernel, which flattens as depth grows; the source illustrates this on odd-even MNIST classification and finds that the less flattened finite-width kernel can have lower bias in one parameter regime, while in another its bias is worse.

![[Kernel shape renormalization slows the flattening of the Gaussian process kernel with depth]]

The source also applies the same renormalized kernel to a ReLU-teacher feature-selection task with localized gates (Section 4.1, Figure 2), to the dependence of bias and variance on the regularization strength (Figure 3), to the number and unsupervised pretraining of gates on MNIST (Figure 4), and to multiple tasks with bottom-up and combined top-down gates (Section 5, Figures 6 and 7); these applications are described in the paper note [[li2022globally]].

## What it leaves out

- **Fixed gates.** The gates are not trained by the supervised objective. The source shows that unsupervised pretraining of gates improves performance at smaller $M$ (Figure 4), but a theory of learned gates, including attention-like gates, remains open.
- **Asymptotic and finite-order parameters.** The theory is a mean-field saddle-point calculation in the limit $n,m\to\infty$ with $n/m$ fixed and with $M$ and the number of hidden layers fixed. The order parameter matrix of layer $l$ has size $M^l\times M^l$, so for moderate $M$ a network of any fixed large width can eventually leave the thermodynamic regime as depth grows (Section 6). The derivation is heuristic rather than a rigorous proof with error bounds.
- **Posterior equilibrium, not training dynamics.** The theory describes the Bayesian posterior, which the source identifies with the equilibrium of Langevin dynamics with the MSE cost and Gaussian prior. It does not describe gradient-descent dynamics at finite time or sequential learning; comparisons with gradient descent are qualitative, and the source's sequential-learning motivation is not derived from the theory (Sections 3 and 6).
- **No general rule for the sign of renormalization effects.** The source reports that the bias can change in different directions with width and regularization strength depending on the parameter regime, and states that for the regularization strength there is no general rule for when the qualitative behavior changes (Section 4.1). The renormalized kernel can have lower or higher bias than the Gaussian-process kernel depending on the task and parameters.
- **Limited connection to standard nonlinear networks.** The source shows qualitative correspondence with ReLU networks and competitive MNIST performance for large or pretrained $M$, but a full theory of the thermodynamic limit of networks with local nonlinearities such as ReLU remains open (Section 6).

## See also

- [[Deep linear network]] for the model with no gates, where the kernel renormalization is only a scalar and the bias is independent of the regularization parameters.
- [[Deep multi-pathway linear network]] for another linear network with gated parallel pathways and critical learning periods.
- [[Bayesian feature learning at finite width]] for the general finite-width posterior kernel framework that the renormalized kernel belongs to.
- [[Posterior feature kernel of a Bayesian network]] for the hidden-layer kernel whose finite-width correction the renormalized kernel extends.
