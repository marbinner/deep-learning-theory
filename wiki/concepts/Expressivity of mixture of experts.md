---
type: concept
summary: "What sparsely gated mixtures of experts can represent: approximation rates in the intrinsic dimension of the data where the dense rate carries the ambient one, and exponentially many pieces with linearly many experts."
home: "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A shallow mixture-of-experts network's approximation rate on a low-dimensional manifold carries the intrinsic dimension of the data where the dense network's rate carries the ambient one ([[wang2025expressive]], Theorem 4.8 against Theorem 3.1); a dense model with a random bottom layer needs width and samples exponential in the subspace dimension where an LSH-routed sparse learner's forward pass is polynomial in it, the two differing exponentially in $1/\varepsilon$ at inference ([[baykal2022theoretical]], Theorem 4.3 and Eq. (1)).

**Expressivity of mixture of experts** is the study of what a sparsely gated mixture-of-experts network can represent — what functions of its input it can approximate with the best choice of weights, at a given number of parameters and of computations per input — and of what a dense network of the same budget cannot. The question matters because the mixture-of-experts architecture is the standard route to scaling a transformer past a dense model at a fixed compute budget: [[dai2022stablemoe]], [[riquelme2021scaling]] and [[krajewski2024scaling]] train and measure such models, but the theory of what their sparsity buys is thinner. [[wang2025expressive]] and [[baykal2022theoretical]] each prove a theorem that answers the question in one setting: the approximation rate of a shallow expert network on a low-dimensional manifold carries the intrinsic dimension instead of the ambient one, and a depth-$2L$ stack of experts represents piecewise targets with exponentially many pieces using linearly many experts. Both are existence results about the best choice of weights; neither says that training finds the construction, and the empirical work on routing stability and scaling efficiency measures behaviour, not expressivity.

## Intuition

A mixture-of-experts layer replaces one feed-forward network with $E$ of them and a router that activates a few per input. Read one way, the layer is still a dense network — a weighted sum of all $E$ experts — and sparsity buys nothing; it becomes sparse, and gains parameters that scale super-linearly in compute, only when the routing function is restricted to $k \ll E$ non-zero weights per input ([[riquelme2021scaling]], Section 2.1). The mechanism the theory exploits is *localization*. If the target is simple on a low-dimensional piece of the input space — a smooth function on a $d$-dimensional manifold inside $\mathbb{R}^D$, or a low-dimensional subfunction on each region of a partition — then a router that sends each input to the expert of its piece lets every expert solve a small problem, and the network as a whole inherits the parameters of the small problems rather than those of the large one. A dense network has to encode the global structure in one set of weights and pays the ambient dimension; a routed expert network pays the dimension of each piece.

Depth multiplies the effect. One pair of layers routes inputs to experts by the value of one factor of the target; two such pairs compose the representations, so the second pair routes by the *output* of the first. Stacking $L$ pairs gives $E^L$ distinguishable pieces — one choice of expert per factor — while the network holds only $2LE$ experts: the number of pieces grows exponentially in the depth and linearly in the experts, which is beyond what the source's "naive limitation" allows a depth-$L$ network to model if each expert is used independently (Section 5.1). The cost is the routing: every theorem here is about the best choice of weights, and the empirical work of [[dai2022stablemoe]] shows that the router of a trained model can be unstable — the same input assigned to different experts along training — so the expressivity is a property of the architecture, not a guarantee about training.

## The smallest model that shows it

The shallow result is already minimal. [[wang2025expressive]]'s Theorem 4.8 takes a single depth-2 mixture-of-experts layer — one dense layer that routes, one expert layer of $E$ experts — on a target that is arbitrary on a compact $d$-dimensional smooth manifold in $\mathbb{R}^D$. Each expert is a 3-layer ReLU network of width $m$, and the uniform approximation error is at most $\max_i \tilde O(m^{-\kappa(f^\star|_{U_i})/d \wedge 1/2})$: the exponent carries the intrinsic dimension $d$ and the local smoothness of the target, not the ambient dimension $D$. The same target approximated by a dense two-layer ReLU network, the baseline of [[wang2025expressive]]'s Theorem 3.1, carries $D$ in the exponent. The circle in $\mathbb{R}^{16}$ is the smallest instance the source runs: a 1-layer 4-expert MoE with width-10 ReLU experts keeps a test error near $3.4 \times 10^{-4}$ as the ambient dimension grows from 16 to 128 (Table 3 of the source), the empirical support the source draws for the theorem's insight — its 1-4-MoE is a 1-layer MoE with two-layer width-10 experts, not the depth-2 network of Theorem 4.8.

The depth result needs two factors to show its exponential, and [[wang2025expressive]]'s Experiment II is the smallest: a depth-2, 3-expert MoE approximates a piecewise function with $3^2 = 9$ pieces and an error that falls with the expert width, while a depth-1 6-expert MoE of comparable size plateaus (Table 4 of the source). The sparse counterpart of that dense lower bound is the LSH construction of [[baykal2022theoretical]]: a sparse learner whose router hashes the input with locality-sensitive hashing learns an $L$-Lipschitz target on an unknown $k$-dimensional subspace of $[-1,1]^d$ to $\varepsilon$-uniform error with a hash table of size exponential in $k$ but not $d$, against the width exponential in $k$ that [[baykal2022theoretical]]'s Theorem 4.3 proves a dense model with a random bottom layer needs — the two differ exponentially in $1/\varepsilon$ at inference.

## Formal statement

The positive side — what a sparsely routed expert network represents. The first two are the expressivity theorems of [[wang2025expressive]]; the third is its dense baseline, the rate the mixture is compared against.

![[A shallow mixture-of-experts approximates a function on a low-dimensional manifold at a rate in the intrinsic dimension]]

![[A depth-2L mixture-of-experts approximates a piecewise target with exponentially many pieces]]

![[A two-layer ReLU network approximates a smooth target at a rate in the ambient dimension]]

The sparse side of [[baykal2022theoretical]] — what an LSH-routed sparse network represents, and the dense lower bound that shows the gap:

![[An LSH-routed sparse network matches the approximation power of a dense network on a low-dimensional subspace]]

![[A dense network of random bottom layer needs width exponential in the subspace dimension to learn a Lipschitz target]]

The empirical side — the compute-efficiency of fine-grained experts, the expert models of vision, the routing instability of learning-to-route training, and the expert specialization the trained models show:

![[Fine-grained experts make mixture-of-experts models more compute-efficient than dense transformers at every budget]]

![[V-MoE expert models match or improve dense ViT performance at lower compute and open a new Pareto frontier]]

![[A frozen distilled routing strategy lowers the perplexity of a mixture-of-experts transformer]]

![[Routing fluctuation sends the same input to different experts along training]]

![[V-MoE experts specialize in discriminating between small sets of classes in deeper layers]]

## Evidence and limits

The theorems are constructions: [[wang2025expressive]] builds the approximating weights and says nothing about whether training finds them, and the same holds of [[baykal2022theoretical]], whose bounds are worst-case over the class of targets — every $L$-Lipschitz function on the support for the sparse and dense bounds, every function on the manifold for the shallow result — and hold on the support itself, with no distribution on the inputs and no error off it. The comparison of the shallow result with its dense baseline is per width: the experts of Theorem 4.8 are 3-layer networks, and the source argues in words, not as a theorem, that a dense network needs about $E$ times the activated parameters for the same accuracy. The depth-2L result needs the target to be of the compositional-sparsity class — a composition of low-dimensional subfunctions over chart regions — not merely piecewise, and the warm-up Theorem 5.3 on unit cubes shows how much of the gain is the geometry.

The empirical results are measurements at the scales their sources ran. [[krajewski2024scaling]]'s scaling law is a fit on decoder-only transformers up to 3.7B parameters with the expansion rate fixed at $E = 64$, and its "always more efficient" claim rests on varying the training duration to be compute-optimal for each model: at fixed training time dense models can overtake as models grow (Section 6.3 of the source). [[riquelme2021scaling]]'s gains are for Vision Transformers on image classification at the budgets it ran, and its routing collapse is described as a failure mode its recipe combats, not a proven property. [[dai2022stablemoe]]'s fluctuation statistics are for BASE Layer on its validation set, and its ablations at the scales it ran. None of the empirical results is a theorem about expressivity: they measure what trained models achieve, which the theorems say nothing about.

## Relation to other ideas

The page sits under [[Expressivity]] with the other architecture-power pages. The dense baseline of the shallow result is the [[Curse of dimensionality]] read through [[Approximation rates]]: the exponent of a dense ReLU network's approximation rate carries the ambient dimension, and the mixture's carries the intrinsic one, the same dimension that the [[Universal approximation property]] of shallow networks never escapes. The depth result is the [[Compositional functions|compositional]] reading of expressivity: a target that composes low-dimensional subfunctions is what a stack of routed experts represents with exponentially many pieces, the structured-target side of [[Approximation rates]]. The LSH result connects to the sparse-model literature through the [[baykal2022theoretical|data-dependent sparse model]], whose mask is the router of a mixture-of-experts layer read as an input-dependent indicator.

The empirical side connects to [[Scaling laws for mixture of experts]], the page that collects the fits of [[krajewski2024scaling]] and its successors, and to the routing-stability question of [[dai2022stablemoe]], which is about whether training can realize the expressivity rather than what the expressivity is. The open thread this page leaves: the theorems construct weights and the experiments measure trained models, and no result here connects the two — whether training finds the constructed networks, and whether the constructed networks are what trained models compute, is not stated by any of the sources.