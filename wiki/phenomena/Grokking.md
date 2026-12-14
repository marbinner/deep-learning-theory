---
type: phenomenon
summary: "Generalization that arrives long after the training data has been fitted."
aliases: [Delayed generalization]
home:
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Modular addition task]]"]
frameworks: []
models: ["[[Modular arithmetic tasks]]"]
status: partial
review: draft
---

> [!claim]
> A network trained on a small algorithmic dataset can reach near-perfect training accuracy while its validation accuracy stays at chance, and then, much later in training, its validation accuracy can rise to near perfect.

**Grokking** is the name that [[power2022grokking]] gave to this pattern: a long stretch in which the training loss falls and the test loss does not, followed by a delayed improvement in test performance with no change to the data, the objective or the architecture. It matters because early stopping, which is the usual answer to overfitting, would stop training before the improvement happens, and because the delay separates two things that are usually taken together: fitting the training data and learning a function that generalizes. The effect has become a testbed for asking what training does after the training loss is small, and which solution among the many that fit the data it selects.

## The phenomenon

The first setting is a table of a binary operation. The two operands and the result are presented as unrelated symbols, so the network sees no arithmetic or permutational structure and has to learn the operation from the equations it is given.

![[Modular addition task]]

[[power2022grokking]] trained a decoder-only transformer on such tables and observed the effect directly.

![[Grokking of transformers on binary operation tasks]]

The gap is not a small difference in accuracy. In the example of division modulo 97 with half of the pairs, training accuracy is near one after about $10^3$ steps, and validation accuracy stays at chance until about $10^5$ steps. The network has fitted the training set, and has done so with a solution that does not transfer.

A second regularity accompanies the first: the time to generalize is very sensitive to the size of the training set, while the time to fit it is not.

![[Learning time to generalise grows as the training data shrinks]]

The pattern has since been reported in several other settings: on modular addition with a one-layer transformer ([[nanda2023progress]]), on polynomial regression with a two-layer perceptron and no weight decay ([[kumar2023grokking]]), and on MNIST with a small training set and a large initialization ([[liu2022towards]]). [[thilak2022slingshot]] report that on CIFAR-10 with a vision transformer the best test accuracy typically comes after the onset of a slingshot.

The timing of the transition also depends on how the data are presented. [[kotte2026order]] varied the order, the exposure and the recent support of the training stream on six algorithmic tasks, holding each fixed while the other two changed. Exposure counts are not what matters: with every example seen equally often, a difficulty sort still blocks the transition within the step budget on four of the six tasks.

![[A difficulty sort blocks grokking at fixed exposure]]

Fine-grained order costs little where the global order blocks: a difficulty sort confined within each epoch, so that every stretch of the stream covers the whole difficulty range, costs at most $1.9\times$ with the main difficulty keys (sorting the greatest common divisor task by its label is the exception).

![[A curriculum applied within epochs costs little on six algorithmic tasks]]

At fixed exposure the delay grows with the length of the sorted stretches, setting in at about 22 steps on modular addition modulo 97.

![[The delay of a difficulty sort grows with the length of the sorted stretches]]

Replay separates the support set from its distribution: a small replay fraction makes most of the training set appear within a weight-decay window while the windowed bias barely moves. Replacing a small fraction of the slots of a sorted stream with examples from the whole training set restores the early transition, while replay of only the examples the sort has shown restores it late.

![[Random and difficulty-selected subsets delay the transition, and replay from the whole training set restores it early]]

## The smallest model that shows it

The smallest setting in which the two phases can be computed exactly is least squares with a small weight decay. Take $n$ samples with inputs $X \in \mathbb{R}^{n \times d}$ and labels $y$, and the loss $\mathcal{L}(\theta) = \lVert X\theta - y\rVert^2$. When the data can be interpolated, the stationary set is the affine subspace $\mathcal{M} = \{\theta : X\theta = y\}$, on which the loss is zero. Without weight decay, gradient flow from $\theta_0$ converges to the projection of $\theta_0$ onto $\mathcal{M}$. With a small weight decay, the flow first follows that trajectory, then drifts along $\mathcal{M}$ towards the point of smallest norm. The first phase takes a time of order one and the second a time of order $1/\lambda$.

![[Gradient flow with small weight decay has two timescales]]

![[Gradient flow with small weight decay converges to a minimum-norm stationary point]]

The paper says the slow drift explains the grokking pattern: when the solution the unregularised flow reaches generalises poorly, as large initial weights often do, the drift lowers its norm and simplifies it, and lower norms are associated with better generalization. The two points are different unless $\theta_0 = 0$, and the second phase changes the parameters without changing the training loss. The result is a purely optimisation one: it takes no statistical assumption and says nothing about test loss, and the paper draws the link from the literature rather than proving it. The paper shows the grokking pattern by simulation in matrix completion, and in a two-layer ReLU network that its framework does not cover.

![[Grokking in matrix completion and a two-layer ReLU network]]

For addition, the smallest model with a representation is a pair of learned embeddings and a decoder. Each symbol gets a vector, the vectors of the two operands are added, and a decoder maps the sum to the predicted symbol. Generalization in this model coincides with the embeddings forming the additive structure of the task.

![[Structured representations predict generalisation on addition]]

## Explanations

The phenomenon is well established; its explanation is not. The explanations below come from different papers, work in different settings, and are not mutually exclusive.

### A generalizing circuit is formed before accuracy rises

The most detailed account is for modular addition with a one-layer transformer. The network that has generalized implements a specific algorithm, and its weights can be read.

![[Fourier multiplication algorithm for modular addition]]

The algorithm is present before the test accuracy rises, and the rise is the last part of a longer process.

![[Grokking proceeds through memorisation, circuit formation and cleanup]]

This resolves the apparent suddenness. The network is making steady progress on the generalizing solution throughout the plateau, measured by the restricted and excluded losses; accuracy does not show that progress until the memorising components are removed and the generalizing circuit dominates the logits. The paper attributes the cleanup to weight decay: the Fourier circuit fits the data with a smaller weight norm than the memorising solution, so weight decay favours it. The analysis is specific to one task and one architecture, and it took substantial manual work.

### Weight decay drives the parameters to a smaller norm

The explanation closest to the exact least-squares case is that weight decay slowly reduces the parameter norm along the set of interpolating solutions. [[boursier2025theoretical]] proves this for gradient flow with a vanishing weight decay, under assumptions that include a bounded trajectory and a stationary manifold — the part of the stationary set the flow reaches — that is a manifold with a gap in its non-zero curvature. The step from a smaller norm to a lower test error is not part of the theorem; the paper argues it from the literature, where smaller norms are associated with better generalization.

In one-layer transformers on modular addition, removing weight decay removes grokking, and other regularizers differ in whether they restore it.

![[Regularisation and limited data for grokking in one-layer transformers]]

Nanda et al. attribute the cleanup to weight decay: the Fourier circuit fits the data with a smaller weight norm than the memorising solution, so weight decay favours it.

### A lazy start is followed by feature learning

A network can begin training in the lazy regime, where its output is approximately linear in the parameters and it fits the data like a kernel method with the features it has at initialization. If the initial kernel is misaligned with the target, that fit generalizes poorly. A later departure from the lazy regime learns features and improves the test loss, with no weight decay needed.

![[Grokking as delayed feature learning from a lazy start]]

In the toy model of this explanation the parameter norm rises during training, so a decreasing norm cannot be the mechanism there. The paper's analysis is for regression, and it reports the same control of the delay on MNIST and on a one-layer transformer, where changing only the output scale makes grokking vanish.

### An instability of adaptive optimizers

A different account places the cause in the optimizer rather than in the objective. With adaptive optimizers and no explicit regularization, the last-layer weight norm can alternate between growth and plateau late in training, and the transitions can coincide with jumps in validation accuracy.

![[Grokking at the onset of slingshots]]

This mechanism is absent with SGD, and suppressing the cycles with a larger adaptive constant suppresses grokking in the paper's setting. It is an observation about the optimizer, with a heuristic account of why the cycles happen, not a derivation.

### A phase between comprehension and memorization

Finally, sweeping the learning rate and weight decay of the decoder separates training into four regions. Grokking is one of them, between a region where training and validation improve together and one where only training improves.

![[Four phases of learning]]

On this account grokking is a phase produced by a decoder that learns slowly relative to the representation, and tuning the hyperparameters can remove it.

## How robust is it?

The observation has been reproduced across tasks, architectures and optimizers.

- **Tasks.** Binary operations modulo 97 and in a permutation group ([[power2022grokking]]); modular addition with primes 53, 109 and 113 ([[nanda2023progress]]); polynomial regression ([[kumar2023grokking]]); MNIST with 1,000 examples ([[liu2022towards]]).
- **Architectures.** One- and two-layer transformers, MLPs, deep linear networks and a two-layer ReLU network.
- **Optimizers.** Adam, AdamW, RMSProp and, for the polynomial task, plain gradient descent ([[kumar2023grokking]]).
- **Where it does not appear.** With 60% or more of the pairs in the modular addition task the network generalizes immediately, and with 10% or 20% it does not grok within the budget ([[nanda2023progress]]). For a larger prime, 401, the paper could not induce grokking by varying weight decay. Some operations are only memorized at every data fraction tried ([[power2022grokking]]). When the model sees fresh data at every step, training and test performance move together and there is no gap ([[nanda2023progress]]); [[kumar2023grokking]] states the same condition as the infinite-data limit.
- **What removes it.** Weight decay can shorten the delay, and dropout can also produce grokking, while an $\ell_1$ penalty did not in the one-layer transformer ([[nanda2023progress]]). Raising the adaptive optimizer's constant removes the cycles and with them grokking ([[thilak2022slingshot]]). Increasing the output scale lengthens the delay in the feature-learning account, and reducing it makes the delay vanish ([[kumar2023grokking]]). Replaying examples from the whole training set inside a sorted stream restores the early transition, while a difficulty sort confined to each epoch costs little ([[kotte2026order]]).

> [!contested] Is weight decay necessary?
> [[nanda2023progress]] reports that one-layer transformers on modular addition do not grok without weight decay or another regularizer, while [[kumar2023grokking]] reports grokking with no weight decay and a parameter norm that rises during training. The two sets of experiments differ in task, architecture and loss. Neither claim is stated as universal.

## What is not understood

- **When the transition happens.** These papers do not predict the onset time from the task, the architecture and the hyperparameters. [[boursier2025theoretical]] identifies a timescale of order $1/\lambda$ for the slow drift, but does not predict the test error. [[nanda2023progress]] says it lacks a general notion of criticality for the transition, and [[kumar2023grokking]] says it has no sharp characterization of the sample size or time at which it occurs. [[kotte2026order]] locates the onset of the delay of a difficulty sort at about 22 sorted steps on modular addition modulo 97 — a length that neither Adam's momentum timescale nor the weight-decay window explains — but does not derive which timescale sets it.
- **Why the generalizing solution is found.** The circuit account shows that a generalizing circuit exists and is formed before the accuracy rises, but not why training finds it rather than only memorising. The discussion in [[nanda2023progress]] offers lottery-ticket and random-walk pictures as speculations, and does not settle between them.
- **The relation to double descent.** [[power2022grokking]] say the phenomenon "might be distinct" from double descent, because the second descent of the loss happens far after the training loss first becomes small and accuracy does not behave non-monotonically; [[liu2022towards]] call it "somewhat reminiscent" of epoch-wise double descent.
- **From norm to test error.** The optimization result that a small weight decay carries the endpoints to a KKT point of the minimum-norm problem on the stationary manifold is proved under assumptions that exclude settings in which the iterates diverge, such as separable classification, and it says nothing about test risk. The claim that the low-norm solution generalizes better is supported by other work and by the simulations, not by that theorem.
- **Beyond small tasks.** The mechanistic account is for a one-layer transformer on modular addition, and its authors say that scaling it to larger models and other tasks is open.
