---
type: phenomenon
summary: "Trained weight matrices and representations tend to have low effective rank."
home:
  - "[[Feature learning]]"
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: []
frameworks: []
models: ["[[Matrix factorization]]"]
status: partial
review: draft
---

> [!claim]
> Deeper networks, linear and non-linear, map their inputs to embeddings of lower effective rank, at initialization and after training, and the solutions they converge to have lower effective rank than those of shallower networks.

**Low-rank bias** is the name [[huh2023low]] gave to the observation that depth, by itself, pushes a network towards low-rank solutions: the features a deeper network computes occupy fewer directions, and the matrix a deeper factorization learns has a smaller [[effective rank of a matrix (definition)|effective rank]]. The observation matters because it joins two lines of work that had been developing separately. The first is the implicit bias of gradient descent on [[matrix factorization regression]], where the question was which interpolating solution the algorithm reaches: [[gunasekar2017implicit]] conjectured it is the one of minimum nuclear norm, proved it for commuting measurements, and conjectured the commuting condition away; [[arora2019implicit]] extended the commuting proof to arbitrarily deep factorizations and showed that no Schatten quasi-norm can be the implicit regularization of a deep factorization; [[razin2020implicit]] and [[li2021towards]] then gave problems in which the solution is not the minimum-norm one. [[huh2023low]] frame the relation themselves: minimum-norm solutions are "equivalent to finding low-rank solutions" only "in special cases". The second line is the practice of over-parameterizing layers for accuracy: [[huh2023low]] show that splitting a layer into a product of two matrices, which leaves the function unchanged, improves classification and beats explicit rank penalties. What both lines share is a preference for solutions that use few directions, and this page collects what is known about it.

## The phenomenon

The measurements that established the phenomenon are those of [[huh2023low]]: the depth of a network is varied, and the effective rank of the [[feature Gram matrix (definition)|feature Gram matrix]] of the features it computes is measured, at initialization and after training.

![[Deep networks are biased towards low-rank embeddings of the data]]

Four things are observed. At random initialization, the distribution of the effective rank shifts to lower values as the number of layers grows, for linear and non-linear networks alike. After training with gradient descent to zero training error, the converged solution of a deeper network has lower effective rank than that of a shallower one, even when both reach zero error. The bias is not specific to gradient descent: it persists under momentum, ADAM, L-BFGS and CMA-ES — all of which reach zero training loss — and under random search, which the source runs as $100{,}000$ random initializations keeping the best sample and which does not reach zero training loss. And it is not explained by initialization: re-initializing a shallow network with the layer distribution of a deep one still leaves depth in control of the effective rank of the converged solution.

The same paper reports the flip side of the bias, on tasks whose target is not low rank.

![[Deep networks cannot fit high-rank linear functions]]

On least-squares tasks with target rank up to $64$, deeper ReLU networks reach a higher training loss than shallow ones. The source reads this as evidence for the bias: depth makes the network poor at fitting what it is biased against.

The bias can be used. Splitting each layer of a network into a product of two matrices, which leaves the function the network computes unchanged, induces the low-rank bias without adding expressive power, and it improves classification.

![[Linear over-parameterization improves image classification and beats explicit rank regularizers]]

## The smallest model that shows it

The smallest model in which the bias is proved is a product of i.i.d. Gaussian matrices. In the limit of infinite width, the effective rank of the product decreases with the number of factors.

![[The effective rank of a product of random Gaussian matrices decreases with the number of factors]]

This is a statement about initialization, not about training: it says that a deeper random network starts out biased towards low rank, in the sense of [[Deeper networks map more parameter volume to low-rank embeddings]], the conjecture the source proposes. The conjecture is not proved, and the source is explicit that uniform sampling of the parameters is not the same as what gradient descent explores.

The dynamics of training are known exactly in one model: [[matrix factorization regression]] under [[gradient flow (definition)|gradient flow]]. There, the bias takes the form of a preference for rank over norm.

![[Gradient flow on a deep matrix factorization drives every norm to infinity while minimizing rank]]

On the [[Two-entry matrix completion problem]], gradient flow on a depth-$L \ge 2$ factorization drives every norm and quasi-norm to infinity while the effective rank and the distance from the infimal rank go to their minima. The construction is for one carefully chosen problem, but it separates the two objectives: on its solution set, minimizing norms and minimizing rank pull in opposite directions, and gradient flow gives up the former for the latter.

![[Gradient flow on a matrix factorization follows greedy low-rank learning and can miss the minimum nuclear norm solution]]

The mechanism behind it is a greedy process. Gradient flow with infinitesimal initialization follows, phase by phase, the trajectory of Greedy Low-Rank Learning: it starts along the top eigenvector direction, reaches a rank-$1$ critical point, and raises the rank by one only when that point fails to minimize the loss. The example the source constructs shows that the solution it reaches need not minimize the nuclear norm, which refutes the conjecture of [[gunasekar2017implicit]].

Depth changes the scale at which this works.

![[Depth makes a deep matrix factorization reach its low-rank solution at a larger initialization scale]]

At depth $2$ the distance from the rank-$1$ minimizer is a power of the initialization scale that depends on the eigengap; at depth $L \ge 3$ it is linear in the scale. Depth makes the low-rank phase effective at larger initialization: [[li2021towards]] state that at depth $\ge 3$ "this rank minimization is more likely to take effect for initialization with practical scale". Whether the bias of a trained network shows up at such scales the source does not say; its conclusion leaves the counterpart of GLRL for deep networks to future work.

The dynamics of the singular values under gradient flow were derived by [[arora2019implicit]].

![[Depth makes the singular values of a deep matrix factorization grow at depth-dependent rates]]

Each singular value of the product matrix evolves with a rate that grows with its size, raised to the power $2 - 2/N$ in the depth $N$: small singular values are attenuated and large ones enhanced, more strongly the deeper the factorization. The source reads this as an implicit regularization towards low rank that intensifies with depth, and supports it with experiments at small learning rate and near-zero initialization.

## Explanations

Three explanations have been given. [[huh2023low]] say that their conjecture and the theoretical works on gradient-descent biases "are not mutually exclusive and are a likely complement"; the three accounts below are the article's own grouping. The first is about what the algorithm does, the second about what the parameterization does, and the third about why any of it helps.

The first is the greedy process above. Gradient flow on a factorization does not minimize a norm; it raises the rank one step at a time and stops at the first rank that fits ([[li2021towards]]). The norm picture of [[gunasekar2017implicit]] is recovered only in the commuting case ([[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]]), and [[arora2019implicit]] show that no Schatten quasi-norm can be the implicit regularization of a deep factorization: in their setting the limit is not a local minimum of any Schatten-$p$ quasi-norm for $0 < p < 1$.

The second is the parameter-volume explanation of [[huh2023low]]: deeper networks devote a greater proportion of parameter space to low-rank embeddings, so a typical search, whatever its optimizer, encounters low-rank parameters first. The measurements at initialization support it, and the optimizer ablation is consistent with it, but the source itself notes that the volume of the parameter space is not what gradient descent explores, and the conjecture remains open.

The third is the use of the bias as a regularizer. If the data has a low-rank structure, a bias towards low rank is a prior that matches it, and inducing that bias without adding expressive power should help. [[huh2023low]] report that linear over-parameterization does exactly this on image classification, and beats explicit rank penalties; they do not report a mechanism beyond the bias itself.

What would tell the three apart is a setting in which their predictions differ — a comparison the sources do not propose, but the article reads off them. The greedy process predicts a specific solution, the first rank that fits, and predicts how it depends on the initialization scale. The parameter-volume explanation predicts that the solution depends on the optimizer only through what it explores; the source's optimizer ablation exists to show that the bias is not specific to gradient descent, and is consistent with that prediction, but the source does not run it as a test between explanations. A task whose target is high rank separates the regularizer story from the bias story: the source reports that the bias hurts on the high-rank linear tasks of [[huh2023low]], where "if the underlying mapping is a high-rank or the network is made too deep, depth could have a converse effect on generalization".

## How robust is it?

The bias is robust across optimizers, initializations and architectures, within the measurements of [[huh2023low]]. It appears under momentum, ADAM, L-BFGS and CMA-ES — all of which reach zero training loss — and under random search, which does not; it survives re-initialization with the layer distribution of a deeper network; and it appears in linear networks, in ReLU, Tanh, GeLU and sinusoidal networks, and in convolutional architectures trained on CIFAR and ImageNet.

It is not robust to depth alone. The gain from linear over-parameterization shrinks as the original network grows deeper: Table 3 of [[huh2023low]] reports gains of $+1.8$, $+0.9$ and $+0.4$ on AlexNet, ResNet10 and ResNet18, the caption says "We did not see a noticeable improvement starting from ResNet34", and the text says that starting from ResNet34 the over-parameterized models perform worse. In the matrix-factorization theorems, the setting matters: [[razin2020implicit]] prove their result on one $2$-by-$2$ problem and extend it to larger dimensions and perturbed observations, but the general statement that depth lowers the rank of the learned matrix is not proved. [[arora2019implicit]] prove the nuclear-norm result only for commuting measurements.

The literature disagrees about what the bias is. [[gunasekar2017implicit]] and the minimum nuclear norm view it as norm minimization; [[razin2020implicit]], [[li2021towards]] and the experiments of [[arora2019implicit]] view it as rank minimization, and [[li2021towards]] construct a problem on which the two give different answers. What the papers share is the observation that gradient flow on a factorization gives a product of low rank in the problems they study, and no paper states that the others are wrong about it: [[razin2020implicit]] add that their result "does not formally refute" the minimum nuclear norm conjecture, whose technical assumptions their setting may not satisfy, so the two views are not stated as being in conflict about one observation.

## What is not understood

The central explanation is a conjecture. [[Deeper networks map more parameter volume to low-rank embeddings]] says that deeper networks map more parameter volume to low-rank embeddings, and the source supports it with measurements at initialization, but no theorem connects the volume of the parameter space to what training finds. The source's own theorem is asymptotic in the width and specific to i.i.d. Gaussian layers; the finite-width, trained case is not covered.

The step from matrix factorization to a network is not made. The theorems of [[arora2019implicit]], [[razin2020implicit]] and [[li2021towards]] are about a product of matrices fitted to complete or sense a matrix; the conclusion of [[li2021towards]] says the counterpart of their greedy algorithm for deep neural networks is future work. Whether the low-rank bias of a trained network is the same phenomenon, or an aggregate of low-rank biases in its layers, is open.

The relation to generalization is reported but not explained. [[huh2023low]] show that inducing the bias helps classification and that it hurts on high-rank tasks, but the source does not derive a generalization bound from it, and the mechanism by which a low effective rank improves prediction is not stated. The source observes in training that the effective rank contracts and then increases again, which it calls an unexpected behavior not explained by prior theoretical works.

## See also

- [[Implicit bias of gradient descent]], for the selection among interpolating solutions that this phenomenon is a case of.
- [[Dimensional collapse]], for representations that occupy a subspace smaller than the space available.
- [[Neural collapse]], for the low-rank structure of the last-layer features in the terminal phase of training.
- [[Simplicity bias]], for the preference for simple functions that low rank is one measure of.
