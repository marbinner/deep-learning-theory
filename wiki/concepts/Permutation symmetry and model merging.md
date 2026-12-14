---
type: concept
summary: "Relabelling the hidden units of two independently trained networks so that their weights can be averaged into one model."
home: "[[Optimization]]"
prerequisites: ["[[Linear mode connectivity (definition)]]", "[[Model soup (definition)]]"]
frameworks: []
models: []
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A network is unchanged by a relabelling of its hidden units, so two independently trained networks may compute nearly the same function in two different labellings; finding the relabelling that matches their units and then averaging their weights merges them into one model. That most solutions reached by stochastic gradient descent can be matched this way is a conjecture, proved only at random initialization and observed on some architectures and tasks.

**Permutation symmetry and model merging** is the use of the exact relabelling symmetry of a neural network to put two independently trained models into the same coordinates, so that they can be averaged into one. A [[Permutation symmetry of a neural network|permutation symmetry]] replaces the units of each hidden layer by a permutation of themselves and reorders the adjacent weight matrices; because the activation acts on each unit separately, the function the network computes does not change. Two networks trained from different initializations therefore need not be in different basins at all: they may be the same function up to a relabelling, and the question is whether one can find the relabelling. [[Permutation alignment of two networks|Permutation alignment]] is the search for it, by matching activations or weights, and the merged model is the average of the two after the match. The idea connects the [[Symmetries of the loss landscape|symmetries of the loss]] to [[Mode connectivity]] and to [[Model soup (definition)|model merging]]: it is the exact symmetry that turns a curved or absent path between two minima into a straight one, and it extends weight averaging from models fine-tuned from one initialization to models trained from different ones.

## Intuition

The hidden units of a network have no intrinsic order. If two units of a ReLU network exchange their incoming weights and their outgoing weights, every computation the network performs is the same computation with two names exchanged, so the function and the loss are unchanged. A network of width $m$ therefore has $m!$ parameter vectors that compute exactly the same function in one layer, and the number multiplies over the layers. Training sees only the function: the loss cannot distinguish the labellings, and stochastic gradient descent, which has no reason to prefer one labelling, lands in whichever copy its initialization and its noise lead to.

That is why averaging two trained networks can fail even when they solve the same task. The first unit of one network may detect a feature that the first unit of the other does not; averaging the two first units averages unrelated features, and the average is a network that detects neither. The fix is to choose, for each layer, which unit of the second network corresponds to which unit of the first, apply that relabelling to the second, and average only then. After a good relabelling the two parameter vectors are close, the straight line between them stays in a region of low loss, and the midpoint is a network that performs as well as its parents. The [[Loss barrier along a linear path|loss barrier]] measures how far the segment rises; the ideal relabelling makes it zero, which is [[Linear mode connectivity modulo permutation]].

The search is combinatorial. Activation matching compares the outputs of the units on a set of inputs and solves an assignment problem, which is polynomial. Weight matching compares the weight vectors of the units and solves all layers together, which is NP-hard for more than two layers; the practical algorithm goes layer by layer, and each step is again an assignment problem. The two rules often agree, and the cheaper one, weight matching, needs no data at all.

## The smallest model that shows it

Take a network with one hidden layer of two ReLU units and no bias,

$$f(x) = V_1\,\varphi(w_1^\top x) + V_2\,\varphi(w_2^\top x),$$

with first-layer weights $w_1, w_2 \in \mathbb{R}^d$ and readout weights $V_1, V_2 \in \mathbb{R}$, as in [[Two-layer ReLU network with an unnormalized readout]]. The permutation that exchanges the two units sends $(w_1, V_1, w_2, V_2)$ to $(w_2, V_2, w_1, V_1)$, and the function is unchanged term by term.

Now take two networks that differ only by that exchange: the first has $(w_1, V_1, w_2, V_2)$ and the second has $(w_2, V_2, w_1, V_1)$. Without alignment their average is the network with both units at $\tfrac{1}{2}(w_1 + w_2)$ and readout $\tfrac{1}{2}(V_1 + V_2)$, which computes a different function and, in general, a worse one. With the exchange applied to the second network, the two parameter vectors are identical, the segment between them is a point, and the barrier is zero. This is the trivial case of the conjecture: the two networks are already the same function, and the alignment only undoes a relabelling.

The content of the subject is that networks trained from different initializations are often approximately in this relation, and that a wide enough network at random initialization is exactly in it in the function-space sense of the theorem below. In the theorem the relabelling is found by matching the rows of the first-layer weight matrix: the rows of two independent uniform draws are binned on a grid, matched within each bin, and the unmatched rows are matched arbitrarily; the readout entries are drawn on an interval of width set by $1/\sqrt{m}$, so the error of the interpolated function is controlled by the error in the first layer. The bound is $\tilde{O}(m^{-1/(2d+4)})$.

## Formal statement

The page rests on four definitions, a conjecture and two results. The first definition says what the symmetry is.

![[Permutation symmetry of a neural network]]

The barrier is the quantity that the symmetry is supposed to remove.

![[Loss barrier along a linear path]]

A pair of networks is connected modulo permutation when some relabelling makes the barrier zero.

![[Linear mode connectivity modulo permutation]]

The central claim is the conjecture of [[entezari2022role]]: above a width, most solutions that SGD reaches can be relabelled into one basin.

![[Most SGD solutions are linearly mode connected modulo permutation]]

The only proof at random initialization is for a wide one-hidden-layer ReLU network; for trained networks the mechanism is proved only in the mean-field regime for two-layer networks ([[ferbach2024proving]]), and the conjecture itself is open.

![[Wide one-hidden-layer ReLU networks are linearly mode connected at initialization modulo permutation]]

The procedure that searches for the relabelling, and that the empirical results use, is the next definition.

![[Permutation alignment of two networks]]

The property is not a consequence of the architecture alone. [[ainsworth2023git]] constructs two networks that both fit a simple task perfectly and that no relabelling connects.

![[A pair of perfectly fitting networks can fail to be linearly mode connected modulo permutation]]

The counterexample does not contradict the conjecture, because the conjecture is about the solutions that SGD reaches and the construction is not one of them. The paper reads it as showing that any success in interpolating between permuted networks is due to the bias of the optimization algorithms and the basins they are attracted to, not to the network architectures: to the extent linear mode connectivity is achieved in practice, it is an artifact of the optimization methods, not of the architectures.

> [!notation]
> - $h$ — the one-hidden-layer ReLU function $x \mapsto \varphi(w^\top x)$ that the whole family of [[A one-hidden-layer ReLU function has a continuum of width-two factorizations that no permutation matches]] parameterizes, as that statement writes it; the wiki's [[Error barrier|h]] is the error barrier.

The same point, in the simplest family of parameterizations of one function: [[lin2026spectral]] construct a one-hidden-layer ReLU function whose width-two factorizations form a continuum indexed by a mixing angle, and show that the only permutation of the two units exchanges the ends of the family, so a permutation matches only the two ends of the family, and the interpolation between the matched models generically leaves the set of parameterizations of $h$ and can incur a barrier.

![[A one-hidden-layer ReLU function has a continuum of width-two factorizations that no permutation matches]]

The example is the motivation for the spectral re-basin of the same paper: since the same function has factorizations that permutations cannot reach, the paper compares networks in a coordinate system that reflects the roles of neurons, and its layerwise maps — least-squares solutions of a spectral objective that couples the weights or activations of the two networks with the commutation of their graph shift operators — need not be permutations.

## Evidence and limits

The empirical case is strongest for image classifiers trained from different initializations on one task. [[ainsworth2023git]] reaches zero barrier on MNIST and, with wide ResNets, on CIFAR-10, and lowers the ImageNet barrier by 67%.

![[Permutation matching gives zero-barrier linear mode connectivity between independently trained networks]]

The same idea improves the curves that connect networks when a straight line is not enough. [[tatro2020optimizing]] aligns the neurons before fitting a curve, and the aligned curve is better than the unaligned one.

![[Neuron alignment improves the loss along a learned connecting curve]]

The method has a clear failure at the boundary of its setting: when the two models are trained on disjoint tasks, a permutation of one to the other is not enough, because the features the two models need are not the same features in a different order.

![[Permutation-based merging fails between networks trained on disjoint tasks]]

A softer version of the same alignment relaxes the permutation to an optimal transport plan, which allows units to be matched fractionally and models of different widths to be fused; [[singh2020model]] computes such a plan layer by layer and averages the aligned weights, and reports one-shot fusion of models trained on heterogeneous data. The permutation is the special case in which the plan is a permutation matrix, and the soft version is what one uses when the two models do not have the same number of units.

[[lin2026spectral]] relax it further, to a spectral correspondence: each layer is a graph of its neurons, and the map of the layer is the least-squares solution of an objective that aligns the weights or activations of the two networks and penalizes the commutator of their graph shift operators, so the maps need not be square or bijective and the two networks may have different widths. Where the permutation symmetries are explicitly broken, as in asymmetric networks of different widths, the source reports that the activation-based spectral re-basin reaches the lowest midpoint test loss barriers on CIFAR-10 and ogbn-arXiv and stays competitive on MNIST.

![[Spectral re-basin lowers the loss barrier of asymmetric networks of different widths below matching and transport baselines]]

The limits are the ones the sources state. The conjecture is open; the theorem is at random initialization, not after training, and its rate depends on the input dimension. The empirical successes are on image classification with multilayer perceptrons, VGG11 and ResNet models; [[ainsworth2023git]] lists failure modes that include models of insufficient width, models early in training, VGGs on MNIST, some optimizer and learning-rate combinations, and the ConvNeXt architectures of [[ConvNeXt-L]], which have few permutation symmetries because of their depthwise convolutions. On ImageNet the barrier is lowered but not removed. [[tatro2020optimizing]] aligns networks of the same architecture and improves a curve rather than producing a single averaged model. [[stoica2024zipit]] shows that permutation plus averaging is far below an ensemble when the tasks are disjoint, and that merging features within each model recovers much of the gap. And the counterexample of [[ainsworth2023git]] is read by its authors as showing that any success in interpolating between permuted networks follows from the bias of the optimization algorithms, not from the architectures, so the conjecture is a statement about the solutions the optimizer selects.

The permutation search is itself a limit. Activation matching is a linear assignment problem and is fast; weight matching is NP-hard in general and is solved by coordinate descent over the layers. Neither method certifies that the permutation it finds is the best one, and a failure to find a good permutation is not evidence that none exists.

## Relation to other ideas

- **[[Symmetries of the loss landscape]]** is the general subject. The permutation symmetry is the finite part of it: its orbits are finite sets of parameter vectors, unlike the continuous orbits of the rescaling symmetry, and a minimum is carried to finitely many other minima of the same value. The rescaling symmetry is broken towards balanced weights by the implicit bias of SGD, while all permutations are equally likely, which is why the conjecture is about permutations and not about rescaling.
- **[[Linear mode connectivity]]** is the phenomenon that two runs from one initialization are joined by a straight line of low loss. Permutation alignment asks for the same straight line between runs from different initializations, after a relabelling; the phenomenon is the special case in which no relabelling is needed.
- **[[Mode connectivity]]** is the curved path between independently trained networks. The permutation-aligned straight line is the stronger statement that, after the relabelling, no curve is needed.
- **[[Model soup (definition)|Model soups]]** average models fine-tuned from one initialization, where the models are already in one basin. Permutation alignment extends the averaging to models trained from different initializations, at the cost of the search for the relabelling.
- **[[Task arithmetic and model merging]]** edits a pretrained model by adding task vectors. The two procedures answer different questions: task arithmetic combines abilities acquired from a common base, while permutation alignment combines models that started from different points. They can be composed, by aligning first and then applying the arithmetic to the aligned models.
- **[[Implicit bias of gradient descent]]** is what the conjecture leaves open. The counterexample shows that not every pair of perfect networks is alignable, so the conjecture must be a statement about the solutions the optimizer selects, not about the loss landscape as a whole.
- **[[Equivariant networks]]** is the mirror image: there the symmetry is built into the architecture and acts on the function, while here the symmetry is a redundancy of the parameterization of a fixed architecture.
- What is open, beyond the conjecture itself: an efficient search that scales to transformers, a characterization of the solutions that are alignable, and a theory of why width helps. [[ainsworth2023git]] reports that connectivity after matching emerges during training rather than holding at initialization, and that thin models remain hard; neither is explained by the theorem, which is about wide networks at initialization.
