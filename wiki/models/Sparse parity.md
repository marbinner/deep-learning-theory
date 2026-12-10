---
type: model
summary: "Learning a parity over a few hidden coordinates, with a long plateau that hides steady progress."
home:
  - "[[Feature learning]]"
  - "[[Model systems]]"
prerequisites: ["[[Stochastic gradient descent]]"]
frameworks: []
review: draft
---

> [!claim]
> Sparse parity is a small task in which a network must find a few relevant coordinates from a joint dependence on all of them: it can be learned from few samples, it is hard for any method that reads only noisy correlations, and on small instances gradient descent solves it in a number of steps near that limit while its loss curve stays flat for most of the run.

**Sparse parity** is a binary classification task on the Boolean cube. The label is the parity of a small hidden set of bits, and the inputs are uniform, so no single bit tells the label, and a fixed low-dimensional embedding cannot fit all of the possible parities. The task sits at a known computational limit: it is statistically easy, needing only a logarithmic number of samples, but every statistical query algorithm with constant tolerance needs a number of queries exponential in the size of the hidden set ([[Sparse parity needs exponentially many statistical queries]]). It matters for the theory of deep learning because a two-layer network that solves it with a width that does not grow with the number of bits must learn the relevant coordinates in its first layer, and because the loss curve makes it look as if nothing is learned until the very end, while the weights move throughout ([[barak2022hidden]], Section 1).

## Definition

The task is stated for $d$ input bits in $\{\pm 1\}$, a hidden set of $k$ relevant bits, and the uniform distribution over inputs ([[barak2022hidden]], Section 2).

![[Sparse parity (definition)]]

The label is the product of the relevant bits, so it is a joint function of all of them. Under the uniform distribution the parity functions are orthogonal: the correlation between the label and any parity of a different set of bits is zero, so a learner that guesses a set of bits gets no feedback about which of them are right unless the guess is exactly the hidden set ([[barak2022hidden]], Section 2). This is what makes the task hard for methods that only see correlations, and what a network has to overcome by moving its first layer.

## Why theory uses it

**It separates the statistical from the computational question.** The number of samples that identifies the hidden set is logarithmic in the number of bits, but the number of steps that a correlation-based method needs is exponential in the size of the set. The source puts the gap in the statistical query model, in which a learner sees the distribution only through noisy expectations ([[barak2022hidden]], Section 1 and Section 2).

![[Sparse parity needs exponentially many statistical queries]]

The lower bound is for that restricted model, not for every algorithm: the source notes that noiseless parities are learnable in polynomial time by Gaussian elimination, and that the hard case is the noisy one ([[barak2022hidden]], Section 2). The task is therefore a benchmark at a known computational limit, rather than a claim that the problem is hard for every method.

**The kernel regime cannot solve it at small width.** A fixed embedding of the inputs into a space of dimension much smaller than the number of possible hidden sets cannot fit all of them with a bounded readout: the source proves that a linear method on such an embedding has a parity it cannot classify better than chance ([[barak2022hidden]], Theorem 5). The source concludes that low width necessitates feature learning, which is why the model is used to study [[Feature learning in deep non-linear networks|feature learning]] rather than approximation by a fixed kernel.

**The hidden set has a known size.** Unlike a task on natural data, the parity problem has a parameter $k$ that sets the difficulty and is known to the learner. The source varies it and reports how the time to convergence scales with it, which makes the model a controlled testbed for the cost of finding a joint dependence ([[barak2022hidden]], Section 3).

## What it reproduces

**A long plateau and a sharp transition.** On the small instances, a two-layer network trained by stochastic gradient descent keeps its validation error on a plateau for most of the run and then falls to the optimum in a small fraction of it. The source reports the pattern for almost all of the architectures it tried, and reports that two-layer networks with a polynomial activation at large width and batch size are an exception ([[barak2022hidden]], Section 3.1 and Appendix C.8).

![[Training curves for sparse parity have a long plateau before a sharp transition]]

**A time near the statistical-query limit.** The number of steps to perfect accuracy grows as a power of the number of bits, with the exponent proportional to the parity degree, on the instances with at most thirty bits and at most four relevant bits. The source reports that this is close to the exponential-in-$k$ lower bound for statistical query algorithms, and that the convergence time adapts to the parity degree; at large width the convergence time stops improving, while a larger width reduces the upper tail of the longest runs ([[barak2022hidden]], Section 1, Section 5 and Appendix C.4).

![[SGD learns sparse parities on small instances near the statistical-query limit]]

**Progress that the loss does not show.** During the plateau, the weights at the relevant coordinates move away from their initialization. The source measures this movement and reports that the loss becomes visibly better only once the relevant weights become larger than all of the irrelevant weights, so that the training curve hides a steady drift towards the solution ([[barak2022hidden]], Section 5 and Appendix C.3).

![[Relevant weights move while the loss of a sparse parity network stays flat]]

The source also states that a large enough batch gradient at initialization already contains the relevant coordinates, for a sign-vector initialization and ReLU units, and proves an end-to-end convergence result for a two-layer network of width exponential in $k$ with a batch that grows as a power of the number of bits ([[barak2022hidden]], Section 4.1). These results make the mechanism precise in one regime; the measured runs above are on small instances with batch sizes of at most $1024$.

**A proved positive result at small batches needs a different distribution.** On the uniform distribution, the results above are measured, not proved for a fully connected network at the batch sizes that those runs use; the proved convergence result for a fully connected network on that distribution needs a batch size that grows as a power of the number of bits ([[barak2022hidden]], Theorem 4). A theorem does exist for a family of distributions that places half its mass where the relevant bits correlate with the label, so that the first gradient step points at them: a depth-two network trained by gradient descent reaches small error, while for every fixed embedding and every bound on the norm of the readout there is some member of the family on which every such linear classifier has loss at least $\frac{1}{2}-\frac{\sqrt{N}B_1}{2^{k_1}\sqrt{2}}$ ([[daniely2020learning]], Theorems 1 and 2).

![[Gradient descent learns a planted parity that linear methods on any embedding cannot]]

That family is constructed: half its mass is uniform on the cube and half is uniform outside the hidden set, where the hidden bits are fair and carry the signal, so the distribution itself reveals the relevant coordinates ([[daniely2020learning]], Section 2 and [[Sparse parity target with correlated planted bits]]). The theorem is therefore a statement about that family, not about the uniform sparse parity problem of this page.

## What it leaves out

**The uniform case is not proved for a fully connected network with small batches.** The source states as an open problem whether its theoretical results extend to the small-batch setting and to the full range of architectures and losses, having observed empirically that SGD learns with batches as small as one example; it says that its own convergence theorem needs a batch size that grows as a power of the number of bits and a particular initialization ([[barak2022hidden]], Section 4.1 and Section 6). The measured runtime is evidence for that regime, not a theorem about it.

**The proved plateau is for an idealized architecture.** The source proves a long plateau for gradient flow on the disjoint-PolyNet, an architecture that multiplies one linear function of each of $k$ disjoint blocks of inputs, with the hidden set containing one index in each block ([[barak2022hidden]], Section 4.2 and Theorem 6). The proof does not cover the two-layer network whose curves it resembles.

**The measured scaling does not continue indefinitely.** The source reports that the power-law exponent worsens for larger numbers of bits, and that with a constant learning rate the near-limit scaling does not continue ([[barak2022hidden]], Section 3 and Figure 2). The small instances are the evidence, and the extrapolation to large instances is not.

**The finite-sample and noisy cases are preliminary.** The source reports experiments with a fixed training set and with flipped labels, and leaves a quantitative theory of both to future work ([[barak2022hidden]], Appendices C.5 and C.6). The page's statements are about the online setting with fresh batches and noiseless labels unless they say otherwise.

**The plateau is not universal.** Wide two-layer networks with a polynomial activation of degree $k$ show no plateau in the same setting, and the source reports that the error falls with a roughly linear slope there ([[barak2022hidden]], Appendix C.8). The model therefore shows the plateau in some architectures and not in others, and the difference is one of the things the source leaves unexplained.