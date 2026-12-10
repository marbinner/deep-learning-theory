---
type: concept
summary: Small networks can represent functions that no efficient algorithm learns, and on which gradient descent provably fails, even when the labels come from a network of the same kind.
home: "[[Expressivity]]"
prerequisites: ["[[Supervised learning setup]]", "[[Universal approximation theorem]]"]
architectures: ["[[Multilayer perceptron]]"]
status: partial
review: draft
---

> [!claim]
> A network that represents a function need not be trainable on it: under average-case or cryptographic assumptions no efficient algorithm learns some small threshold networks, and for specific gradient-based algorithms there are targets, including parities and fractal distributions, that a small network represents and that the algorithm fails to learn, provably for parities and by the paper's argument for the fractal distribution.

**Hardness of learning neural networks** is the gap between what a network can represent and what an algorithm can find. [[Universal approximation theorem|Universal approximation]] and the capacity results of [[Expressivity]] say that a network of modest size contains a function; they say nothing about whether a training procedure reaches its weights. The gap has two forms. The first is computational in the broad sense: empirical risk minimization over a network is NP-hard in the worst case ([[abbe2019provable]], Section 1), and under average-case or cryptographic assumptions no polynomial-time algorithm learns some network classes at all ([[livni2014computational]], Section 3). The second is specific to the algorithm: even when the target is efficiently learnable by some method, a gradient-based procedure with limited memory or precision can fail on it, and the failure is not a matter of insufficient data or of a bad local minimum in the usual sense.

The page separates the two because they make different claims. A worst-case hardness result says that every efficient algorithm fails on some distribution; it does not say that a particular optimizer fails on a particular dataset. An algorithm-specific result says that a named class of procedures fails on a named distribution; it does not say that no procedure can learn it. Both are needed to describe the distance between representability and training, and neither implies the other.

## Intuition

A network defines a hypothesis class, and learning is a search through it. Three things can make the search hard, and the results on this page isolate them.

The first is the shape of the class. A depth-two threshold network with $k$ hidden units computes the conjunction of $k$ threshold functions, so it contains every intersection of $k$ halfspaces. Learning an intersection of halfspaces is a problem whose computational hardness was established before deep learning, and a network class that contains it inherits the hardness ([[livni2014computational]], Section 3). The reduction does not use a peculiar dataset: it says that if a polynomial-time algorithm learned every depth-two threshold network, it would solve a problem believed to be intractable, and the belief is stated as an average-case assumption.

The second is the geometry of the target relative to the functions a randomly initialized network computes. A parity on a support of $k$ coordinates changes when any of those $k$ coordinates changes and is unchanged by the others, so it is far from every function that depends on a few coordinates. Two distinct parities agree on exactly half of the inputs, so their correlation is zero. The paper argues, as a claim rather than a theorem, that a randomly initialized network and its small perturbations are essentially uncorrelated with a random parity, so the gradient of the loss carries almost no information about which coordinates belong to the parity, and a descent procedure will generally make little or no progress ([[abbe2019provable]], Section 1.4). For the bounded-memory algorithm, the paper turns this into a proof by comparing the algorithm's output on the true target with its output on a null model, and showing that the two are statistically close.

The third is depth. A deep network can represent a fractal distribution with depth linear in the depth of the fractal and width linear in the input dimension and the number of branches, while a shallow network needs exponentially many units ([[malach2019deeper]], Section 4.1). The representation is compact, but the population gradient of a randomly initialized deep network on a fine fractal is exponentially small, so a gradient-based procedure has nothing to follow ([[malach2019deeper]], Section 5.1). This is the sharpest form of the gap: the function is in the class, the class is the one being trained, and the optimizer still fails.

## The smallest model that shows it

The parity is the simplest target that shows the algorithmic failure, and it is worth working through because every quantity can be written down.

Let the inputs be $x\in\{+1,-1\}^d$ and let the target be $p_J(x)=\prod_{i\in J}x_i$ for a set $J\subseteq[d]$ of coordinates. A parity is a linear function over the field with two elements: writing each coordinate as a sign and each sign as a bit, the label is the product of the signs, which over that field is the sum of the corresponding bits. Gaussian elimination over that field therefore recovers $J$ from $d+\Omega(\log d)$ labelled examples, and the target is efficiently learnable by an algorithm that is not gradient-based ([[abbe2019provable]], Section 1.1).

A network represents the parity with polynomially many units. The paper uses the fact that every Boolean function computable in time $O(T(d))$ is computed by a network of size $O(T(d)^2)$ ([[abbe2019provable]], Section 1), and a parity is computable in linear time by a circuit that adds the relevant bits modulo two. So the target is not outside the class; the difficulty is finding it.

Now run stochastic gradient descent on a polynomial-size network from any initialization, recording each weight with $O(\log d)$ bits and updating only $o(d/\log d)$ weights per step. The network can see only a vanishing fraction of its parameters at each step, and the target is uncorrelated with the functions it can compute at that scale. The result below makes this precise: after $2^{d/24}$ steps the accuracy is still at most $1/2+\beta$. The number of steps is exponential in $d$, so the failure is not a statement about a practical training budget; it says that even a budget far beyond polynomial does not help a procedure of this kind ([[abbe2019provable]], Remark 2).

The fractal example is the same idea in function space rather than in parameter space. A Cantor set is built by repeatedly replacing an interval by two smaller copies, and a deep ReLU network can reverse the construction: each layer undoes one level of the recursion. The resulting network has width $10$ and depth linear in the number of levels. A shallow network cannot do the same, because each hidden unit is a single hyperplane and the fine intervals of the set are too small and too many. The fine Cantor distribution puts almost all of its mass on the last level, where the intervals are smallest, so a randomly initialized deep network sees a function that is essentially zero on the data and has an exponentially small gradient. The representation is compact and the optimization signal is absent at the same time ([[malach2019deeper]], Corollary 4).

## Formal statement

The first statement is the worst-case result. It says that the hardness of learning a depth-two threshold network is not an artifact of a particular algorithm or of a particular data distribution: under the average-case assumption of Daniely, Linial and Shalev-Shwartz, no polynomial-time algorithm learns the class, even in the realizable case and even if it is allowed to return a predictor outside the class.

![[A depth-two threshold network is not efficiently learnable]]

The second statement is the algorithm-specific result for parities. It fixes the network size, the memory per weight, the number of updated weights per step and the number of steps, and concludes that the accuracy stays at chance. The target is drawn uniformly, so the statement is about a random parity rather than about every parity.

![[Bounded-memory stochastic gradient descent fails to learn parities]]

The third statement combines a depth separation with the paper's argument that gradient-based training fails. The distribution is realized by a deep network, is not realized by a shallow one of less than exponential width, and is such that the stated gradient-based procedure is argued to return a network with error $1/2$.

![[Gradient descent fails on a fractal distribution that a deep network realizes]]

## Evidence and limits

The three statements are of different strengths, and the difference matters.

The threshold-network result is conditional. Its conclusion depends on the average-case assumption of Daniely, Linial and Shalev-Shwartz (2014), and the source says that an earlier cryptographic hardness result of Klivans and Sherstov (2006) gives the same conclusion for a constant power of $d$ hidden units. It is a statement about the existence of a hard distribution for every efficient algorithm, not about the behavior of a particular optimizer on a particular sample. A reader who does not accept the assumption is not refuted by the theorem; the theorem is a reduction from the assumption ([[livni2014computational]], Corollary 1).

The parity result is unconditional, but it is about a restricted class of procedures. It bounds the memory per weight and the number of weights updated per step, and it allows a number of steps exponential in $d$. The paper says that the restriction is necessary for its argument: it claims that exact stochastic gradient descent with a careful polynomial-time initialization can learn a random parity, with the proof deferred to a later version ([[abbe2019provable]], Sections 1.1 and 2.3), and it says that its negative results are about the kind of algorithm that deep learning uses, not about every algorithm that could be run on a network. The failure is therefore not a statement that parities are unlearnable; Gaussian elimination learns them from linearly many samples.

The fractal result is unconditional and does not restrict the memory, but it fixes the initialization and the loss. It is an existence statement for a synthetic distribution: for every width $k\ge 10$ and every depth above a logarithmic threshold, there is a fine Cantor distribution that a deep network realizes and on which the paper argues the procedure fails. The optimization claim is argued from the population gradient rather than proved for an arbitrary gradient-based algorithm: Theorem 5 bounds the population gradient at the initialization, and the paper says that stochastic steps may move from it and are "highly unlikely" to converge to a solution with error better than $1/2$ (Section 5.1). The paper's experiments are on the same synthetic distributions, so they illustrate the theorem rather than test it on natural data. The paper also states a general conjecture, that a distribution no shallow network approximates cannot be learned by gradient descent even with a deep architecture ([[malach2019deeper]], Conjecture 1), and the conjecture is open.

What the page does not show is equally important. None of the statements says that a modern network trained on images or text is hard to train, and none gives a lower bound for a specific practical optimizer on a natural distribution. The parity and fractal results are asymptotic, in the input dimension and in the depth respectively, and the worst-case result is asymptotic in the number of neurons; the constants are not tuned for practice. The positive results in the same papers point the other way: sufficiently over-specified networks have easy global optima ([[livni2014computational]], Section 2), and constant-depth polynomial networks are learnable in polynomial time (Section 4.2). The page is about the cases in which those positive results do not apply, not about a general pessimism.

## Relation to other ideas

- [[Depth separation]] is the statement that a deep network represents a target compactly that a shallow one needs exponentially many units for. The fractal result here adds the optimization: a depth separation by itself does not say that the deep network is trainable, and the fine Cantor distribution is a case in which the paper argues it is not. The approximation results on that page and the failure here are about different questions, and the page says so.
- [[Universal approximation theorem]] is the extreme positive statement about representation: one hidden layer suffices for every continuous target if the width may grow without bound. The results here show why that theorem cannot be read as a statement about learning: the width it needs may be exponential, and even when the width is polynomial the optimization can fail.
- [[Spurious local minima]] is the classical optimization obstruction: a nonconvex objective with a bad local minimum. The parity and fractal results are not of that form. For the fractal distribution the population gradient is small near the initialization rather than pointing to a wrong minimum; for parities the paper argues that the descent stays in a flat region where no significant progress is made.
- [[Computational-statistical gaps]] is the general phenomenon in which an efficiently computable algorithm needs more samples than an information-theoretic argument allows. The threshold-network result is a gap of this kind at the level of running time; the parity result is a gap between what a gradient method and a linear-algebra method can do with the same samples.
- [[Lazy and rich regimes]] describes the kernel-like regime in which training is analyzable and often succeeds. The hardness results are about what lies outside that regime, or about targets for which the kernel that the initialization induces is uncorrelated with the label.
- [[Statistical query framework]] is the model in which many of the lower bounds for gradient methods are stated. The bounded-memory result of [[abbe2019provable]] is proved by a different route, but it reaches a similar conclusion: a procedure whose memory per weight is logarithmic and which updates a sublinear number of weights per step cannot learn a parity of growing support.
- [[Multilayer perceptron]] is the architecture of every statement on this page. The threshold network of the first statement, the polynomial-size network of the second and the ReLU network of the third are all feed-forward networks of this family; none of the results concerns a convolutional, recurrent or attention network as such.
