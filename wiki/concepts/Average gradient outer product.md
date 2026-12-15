---
type: concept
summary: "The average gradient outer product of a predictor, and the claim that a trained network's weight Gram matrices are proportional to it — the mechanism behind feature learning, neural collapse and grokking in kernel machines."
home: "[[Feature learning]]"
prerequisites: ["[[Gradient descent (definition)]]"]
frameworks: []
models: []
explains: ["[[Neural collapse]]", "[[Grokking]]"]
status: partial
review: draft
---

> [!claim]
> The [[Neural feature matrix|neural feature matrix]] of every layer of a trained deep network is proportional to the [[Average gradient outer product (definition)|average gradient outer product]] of the network at that layer, and the average gradient outer product is the mechanism through which features are learned, through which [[Neural collapse]] forms, and through which kernel machines grok.

The **average gradient outer product** (AGOP) of a predictor over a training sample is the average of the outer products of the predictor's input gradients with themselves. It is a property of any differentiable predictor — a neural network or a kernel machine — and it says which input directions the predictor is sensitive to on average over the training data. Its top eigenvectors are the directions along which the predictor's output changes the most, which the sources read as the most relevant features of the data for the task. It matters because it connects two things that usually are studied apart: what a network computes (its gradients, which any predictor has) and what its weights are (whose Gram matrix a layer's [[Neural feature matrix|neural feature matrix]] is). The [[Neural feature ansatz]] says the two are proportional in a trained network; the [[Recursive feature machine]] and the [[Deep recursive feature machine]] turn the proportionality into an algorithm that gives feature learning to a kernel machine.

## Intuition

A trained predictor is not sensitive to every input direction equally. Directions that the task does not use — noise dimensions, irrelevant attributes — the predictor barely depends on; directions the task lives on, it depends on strongly. The average gradient outer product measures exactly this: it is the covariance of the predictor's input gradient over the training sample, so its large eigenvalues mark the directions the predictor uses and its small ones the directions it ignores. Projecting the data onto the top eigenvectors of the AGOP therefore keeps the task-relevant variation and discards the rest.

The claim of the neural feature ansatz is that a trained network does this to itself, layer by layer: the Gram matrix of a layer's weights, which fixes how the layer scales and rotates its inputs, ends up proportional to the AGOP of the network above that layer. The mechanism is the same at every depth: a layer learns the features its output needs by aligning its weights with the average sensitivity of the predictor it feeds.

## The smallest model that shows it

The smallest setting in which the proportionality is exact is gradient descent on a single trainable layer from zero initialization. With the weights at zero and one training sample, the gradient outer product of the predictor is proportional to the Gram matrix of the weights at every step, for any inner function; with any number of training samples, and an inner function that is zero at the origin with non-zero gradient there, proportionality holds after the first step (Propositions 1 and 2 of [[radhakrishnan2022mechanism]]). The source proves the deep case — a deep ReLU network with a fixed first layer, Gaussian inputs, the gradient independence ansatz, and infinite widths above it — by applying Theorem 1 recursively, layer by layer.

## Formal statement

The definition of the AGOP itself:

![[Average gradient outer product (definition)]]

The ansatz that relates it to the weights of a trained network:

![[Neural feature ansatz]]

The provable cases of the ansatz, one gradient step from zero weights and the deep ReLU limit:

![[The first gradient step from zero weights makes the gradient outer product proportional to the weight Gram matrix]]

![[The neural feature ansatz holds for a deep ReLU network with a fixed first layer and infinite later widths]]

The two mechanisms the ansatz explains in the Deep RFM and in trained networks:

![[Deep RFM converges exponentially to a collapsed Gram matrix in the high-dimensional limit]]

![[The right singular structure of a layer causes most of the within-class variability collapse in trained networks]]

The algorithmic consequence, and the two properties of the collapsed kernel that the sources prove:

![[Recursive feature machine]]

![[The collapsed Gram matrix is the unique optimum of relaxed parametrized kernel ridge regression]]

![[A random feature map separates nearby points and does not collapse them]]

## Evidence and limits

The evidence is a mix of proofs in limits and correlations on trained networks. The exact proportionality is proved for one step from zero weights, for two steps with linear activations at depth two, and for a deep ReLU network with a fixed first layer, Gaussian inputs, the gradient independence ansatz, and the widths above the first sent to infinity, applied layer by layer ([[radhakrishnan2022mechanism]]). For a finite network trained to convergence there is no proof; the sources report correlations between the neural feature matrix and the AGOP. In [[radhakrishnan2022mechanism]] the networks of Figure 2 are trained by stochastic gradient descent with the first layer initialized near zero: the median correlation across layers is above $0.85$ on 121 tabular classification tasks (Figure 2A). The first-layer correlation is above $0.97$ on four CelebA tasks (Figure 1B). In [[beaglehole2024average]] the MLPs and ResNets are trained by stochastic gradient descent with small initialization of the intermediate layers, and the correlations at the end of training are about $0.74$. The alignment is strongest where feature learning is argued to occur: finite width and initialization near zero.

The Deep RFM results are theorems about a kernel machine, not about a trained network: the exponential convergence of [[Deep RFM converges exponentially to a collapsed Gram matrix in the high-dimensional limit]] is proved in a high-dimensional limit with centered kernels a small linear perturbation of the dot-product kernel, and the step from the machine to the network goes through the ansatz, which is empirical. The measurements of trained networks ([[The right singular structure of a layer causes most of the within-class variability collapse in trained networks]]) are of one metric — the within-class-to-between-class variability ratio — in one training regime, on three architectures and three datasets. The grokking result ([[A recursive feature machine groks modular arithmetic through block-circulant features]]) is at one modulus on four tasks, and its block-circulant structure is an observation of the final feature matrices, not a theorem that training must find it.

The ansatz is a conjecture about networks trained by gradient descent in general; nothing proves it for a finite network trained to convergence. Its limits are the limits of its proofs: one or two steps, zero initialization, linear activations, or infinite widths with the gradient independence ansatz.

## Relation to other ideas

The AGOP is the sample-and-model counterpart of the **expected gradient outer product** of the target function, the average of the outer product of the gradient of the target over the data distribution, which is fixed by the population and contains specific useful information such as low-rank structure. Where the target's expected gradient outer product is low rank, as in multi-index models, the AGOP recovers that structure as a dimension-reduction tool; on modular arithmetic it does not, and recovers block-circulant features that are not low rank ([[mallinar2024emergence]]).

The [[Neural feature ansatz]] is the bridge between the AGOP and the weights; the [[Recursive feature machine]] and the [[Deep recursive feature machine]] are the algorithms built on it. The collapsed Gram matrix of [[The collapsed Gram matrix is the unique optimum of relaxed parametrized kernel ridge regression]] is the kernel that neural collapse asks for, and [[Deep RFM converges exponentially to a collapsed Gram matrix in the high-dimensional limit]] shows the Deep RFM iteration converges to it. The [[Grokking]] of [[A recursive feature machine groks modular arithmetic through block-circulant features]] is the AGOP mechanism read as a delayed generalization: grokking occurs in a kernel machine that has no gradient descent, and the source attributes the transition entirely to the gradual improvement of the features, its progress measures improving through the plateau while the test accuracy is flat.

The AGOP also connects to the [[Neural collapse]] literature: the within-class variability collapse (DNC1) and the simplex equiangular tight frame property (DNC2) are the two properties the Deep RFM results explain, and [[The right singular structure of a layer causes most of the within-class variability collapse in trained networks]] locates the DNC1 collapse in the right singular structure of trained networks' weights, which the ansatz reads as projection onto the AGOP.