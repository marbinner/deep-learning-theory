---
type: concept
summary: "Deep networks of fixed, small width are also universal, and the minimum width depends on the input dimension, the target class and the activation."
home: "[[Expressivity]]"
prerequisites: ["[[Universal approximation theorem]]", "[[Multilayer perceptron]]"]
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A ReLU network of hidden width $d+1$ approximates every continuous real-valued function of $d$ variables on the unit cube to any accuracy, and no smaller width does; for targets in an Lq space the threshold is the larger of $d+1$ and the output dimension, and for continuous maps from the interval to the plane it is three.

**Width-bounded universal approximation** is the dual of the classical universal approximation theorem. The classical theorem fixes the depth, often at one hidden layer, and lets the width grow without bound; the width-bounded question fixes the width and lets the depth grow. The size of the network is then paid for in depth rather than in width, and the question is what the smallest width is at which depth can still buy every continuous target. The answer is finite and small: for ReLU networks and a scalar continuous target it is exactly the input dimension plus one, as [[hanin2017approximating]] proved; [[lu2017expressive]] showed that width $d+4$ suffices for L1 targets, and [[park2020minimum]] later characterized the width for Lq targets. The threshold depends on the target class and on the activation, and the results below state it in each case.

## Intuition

A network's width is the number of coordinates its signal has between layers. A network of hidden width $d$ maps the input space $\mathbb{R}^d$ through $\mathbb{R}^d$ at every layer, so each layer is an affine map of a $d$-dimensional space followed by the ReLU, which folds the space but does not add a dimension. [[hanin2017approximating]] turns this into a lower bound: the bounded level sets of a width-$d$ ReLU network have a special form, and a target with a level set that is the boundary of a ball inside the cube cannot be followed by such a network. The paper's example is the squared distance from the centre of the cube, whose level set at a suitable value is a sphere around a ball, so every width-$d$ network misses it by a constant.

One more unit removes the obstruction. With width $d+1$, the $d$ input coordinates can be carried through every layer while one more unit accumulates the computation, and the construction of [[hanin2017approximating]] builds every continuous function from maxima and minima of affine functions, each of which a ReLU network of width $d+1$ computes. The same paper bounds the depth needed in terms of the modulus of continuity of the target: the width is fixed at $d+1$ and the depth grows as the target becomes harder to approximate.

The mechanism is clearest for targets in an Lq space, where [[park2020minimum]] gives a coding scheme. An encoder quantizes the $d$ input coordinates and concatenates them into one scalar codeword; a memorizer maps that codeword to a codeword of the target; a decoder expands the target codeword into the output coordinates. The encoder needs $d+1$ units, the memorizer two, and the decoder as many as the output has coordinates, so the widest stage needs the larger of $d+1$ and the output dimension. The construction does not preserve the input in every layer, which is why it reaches a smaller width than the earlier proofs.

## The smallest model that shows it

Take $d = 1$, so the target is a continuous function on an interval and the theorem says the minimum width is two. A width-one ReLU network is a composition of scalar affine maps and the ReLU, and by the lemma of [[hanin2017approximating]] its bounded level sets are single points. The squared distance from the midpoint of the unit interval has the value $1/4$ at both ends and a smaller value in between, so no width-one network approximates it to arbitrarily small accuracy; a width-two network approximates every continuous function on the interval, by the upper bound of the same theorem.

## Formal statement

The object that every result is about is a network whose hidden layers are bounded in width; [[park2020minimum]] and [[hanin2017approximating]] define it and the smallest width at which approximation is possible as follows.

![[Width-bounded feed-forward network]]

![[Minimum hidden width]]

The first result on the page is due to [[lu2017expressive]]: a width of $d+4$ units, for targets that are only integrable, in the L1 norm on the whole space.

![[Width d plus four suffices for L1 approximation by ReLU networks]]

The sharp answer for continuous targets and a scalar output is exactly $d+1$, three units below that first bound, and it is exact in both directions; [[hanin2017approximating]] proves it.

![[The minimum width for uniform approximation by ReLU networks is d plus one]]

For Lq targets, [[park2020minimum]] characterizes the threshold exactly, including the dependence on the output dimension, by the coding scheme above.

![[The minimum width for Lq approximation by ReLU networks is the larger of d plus one and c]]

The Lq threshold does not carry over to the uniform norm. [[park2020minimum]] shows a case in which it fails, one input and two outputs, where the minimum width is three rather than two.

![[The minimum width for uniform approximation of maps from the interval to the plane is three]]

## Evidence and limits

- **The thresholds are for the ReLU activation.** The exact results above are stated for ReLU networks; for $L^q$ targets on a compact set, [[park2020minimum]] proves a larger upper bound for a general continuous non-polynomial activation that is continuously differentiable at one point with nonzero derivative there, namely the larger of the input dimension plus two and the output dimension plus one, and leaves the exact value open. The minimum width is therefore a property of the activation as well as of the target class, not of depth alone.
- **The uniform and Lq cases differ.** [[park2020minimum]] shows that the Lq minimum width is the larger of $d+1$ and the output dimension, and that the same formula fails for continuous maps from the interval to the plane, where width three is needed. That lower bound is proved only for one input and two outputs; the paper does not characterize the uniform minimum width for general output dimensions.
- **Skip connections remove the threshold.** [[hanin2017approximating]] remarks that with skip connections a network of hidden width one is already universal if the depth is unbounded, because a wide hidden layer can be turned on its side. The thresholds are statements about feed-forward networks without skip connections.
- **The width is counted differently in the three papers.** In the results of [[park2020minimum]] and [[hanin2017approximating]] the width is the maximum over the hidden layers, and the input and output layers are not counted. [[lu2017expressive]] instead defines the width as the maximal number of nodes in a layer, input and output included; its construction carries the $d$ input coordinates through every layer and adds four units, so its width $d+4$ is also the hidden width.
- **Existence, not training.** Every result chooses the weights and the depth for the target and the accuracy. None of them says that gradient descent finds such a network.
- **No rate in the width.** The results fix the width and say nothing about how the error falls as the width grows; the depth is allowed to grow, and [[hanin2017approximating]] bounds it in terms of the modulus of continuity of the target. A rate in the size of the network for a class of targets is the subject of [[Approximation rates]].

## Relation to other ideas

- **The width-bounded theorem is the dual statement.** [[Universal approximation theorem]] fixes one hidden layer and lets the width grow; the results here fix the width and let the depth grow. [[lu2017expressive]] presents the width-bounded theorem as a dual of the depth-bounded one.
- **Depth can substitute for width.** [[lu2017expressive]] also proves a width-efficiency lower bound: for every integer $k \ge d+4$ there is a depth-three network of width $2k^2$ such that, for every parameter bound $b > 0$, no network of width at most $k^{3/2}$ and depth at most $k+2$ with parameters in $[-b,b]$ approximates it in L2 to arbitrary accuracy, so reducing width costs size in depth. [[Depth separation]] treats the same trade-off in the other direction, where depth is the resource that a shallow network cannot match.
- **The target class decides the threshold.** The gap between the Lq threshold and the uniform threshold in [[park2020minimum]] is a reminder that universality is relative to a norm and a class of targets. [[Approximation rates]] takes up the quantitative version of the same question, where the error is bounded as a function of the size rather than merely sent to zero.
- **What the width does not settle.** A finite width says nothing about which functions a trained network reaches, which is the subject of [[Generalization|generalization]] and of the optimization theory of [[Overparameterization|overparameterized]] networks. The results here are about the closure of the functions a network can compute, not about the functions training selects.
