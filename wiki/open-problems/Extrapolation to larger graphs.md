---
type: open-problem
summary: "What local statistics of training graphs suffice to predict when a learned message-passing rule will work on larger graphs?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> A [[Message-passing GNN|message-passing]] network trained on a small set of graphs: which statistics of the training graphs, computed before training, say whether the rule the network learns will hold on larger graphs?

## The question

No paper states this question as a single conjecture, so the page embeds the conjecture [[xu2021how]] comes closest to, [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]] — a network extrapolates when its architecture and input representation already encode the task's non-linearity, so that every MLP module only has to learn a nearly linear step. What that conjecture says and what it leaves open are both about the training set, and both fall short of the question this page asks.

![[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]

The conjecture of [[xu2021how]] is a statement about one network and one task: if the modules of a network only have to learn linear steps, then some training set makes it learn the target to any accuracy. It says nothing about which training graphs make that happen, and nothing about how large the graphs the trained network must then work on may be. Two of the sources on this page make the training graphs part of the answer — [[xu2021how]] through the four degree statistics its Theorem 3 requires of the training set, [[nerem2025graph]] through the constructed small path graphs its theorems require the training set to contain — and neither states a rule that predicts extrapolation to larger graphs from the statistics of an arbitrary training set. What is missing for a precise statement is a criterion on the training graphs, of the kind those two sources give for one task each, that says which local statistics of the training graphs are the ones that decide whether the learned rule holds beyond them.

The question is the extrapolation half of the generalization question for [[Message-passing GNN|message-passing networks]] on graphs. A network trained on small graphs is asked to predict on larger ones, and the training graphs are all it ever sees: the labels on larger graphs are not in the data, so what the network computes on them is fixed by what it learned on the training set and by the architecture — the setting [[xu2021how]] define as extrapolation error. The sources below show that the same architecture can extrapolate or not, depending on the aggregation and on the training graphs. The page asks for a criterion: a property of a training set — a statement about the degrees and the other local statistics of the graphs in it — that decides, before training, whether the rule a network trained by gradient descent learns will hold on graphs larger than any it saw.

## What is known

What is known is two proved statements (Corollary 1 and Theorem 3) and one hypothesis on the max degree task of [[xu2021how]], two theorems and one experiment on the shortest-path task of [[nerem2025graph]], two theorems and one experiment on the harmonic task of [[ko2021learning]], and no criterion that spans the three tasks. The results below each hold in the setting its note names.

**For the max degree task, sum-aggregation and sum-readout do not extrapolate, while a max-readout network does; the general hypothesis is that encoding the non-linearity lets a network extrapolate.** [[xu2021how]] prove that a [[Message-passing GNN|message-passing]] network with sum-aggregation and sum-readout does not extrapolate the max degree, because the max function is not a composition of piece-wise linear functions and the readout MLP would have to learn a function that is not piece-wise linear outside the training data:

![[GNNs with sum-aggregation and sum-readout fail to extrapolate the max degree]]

The encoding can live in the architecture: [[xu2021how]] prove that a one-layer max-readout network trained with squared loss in the NTK regime, when all nodes carry the same feature and the degree features of the training graphs span $\mathbb{R}^4$, learns the max degree, and report that in its experiments the same network extrapolates to test graphs of 50 to 100 nodes when it trained on graphs of 20 to 30 (Appendix C.5).

![[One-layer max-readout GNNs learn the max degree when the training features span R to the fourth]]

The source presents the theorem as evidence for the conjecture above: with max-readout the network extrapolates the max degree, with sum-readout it does not (Figure 6(a) of [[xu2021how]]). Separately, on the $n$-body problem the source reports that an improved input representation that leaves the MLP modules only linear steps to learn makes the same network extrapolate to unseen masses and distances where the original features do not (Figure 6(b)).

**On the shortest-path task, a small training set that covers the cases of the proof forces the Bellman-Ford update on every graph.** [[nerem2025graph]] prove that a one-layer MinAgg GNN that computes the Bellman-Ford update to within a small fraction of its own accuracy on a fixed set of eight small path graphs computes one-step distances on every graph to within relative and additive error of that accuracy:

![[A one-layer MinAgg GNN trained on eight small path graphs computes one Bellman-Ford step on every graph]]

The full theorem of [[nerem2025graph]] covers an $L$-layer MinAgg GNN whose $L_0$-regularized loss on a training set containing the constructed path graphs is within a small tolerance of its global minimum:

![[A MinAgg GNN trained to a low regularized loss on a small training set implements Bellman-Ford steps on every graph]]

The guarantee of [[nerem2025graph]] holds on every graph, not only on graphs of the training sizes, and the source reaches its hypothesis in practice with $L_1$-regularized gradient descent: the trained two-step network keeps its test error near 0.003 on Erdős–Rényi graphs from 100 to 1000 nodes, while the unregularized model's error grows about threefold when the trained network is iterated:

![[The test error of an L1-regularized two-step MinAgg GNN on Erdos-Renyi graphs does not grow from 100 to 1000 nodes]]

**The training graphs enter the answer differently across the sources.** On the max degree task, [[xu2021how]] report that the extrapolation errors are higher when the training graphs are 4-regular, cycles or ladder graphs, and that the condition of Theorem 3 is violated when all training graphs have the same max or min degree, as they are for path, regular, cycle and ladder families (Figure 7 of the source); on the shortest-path task the extrapolation errors follow a U-shaped curve as the sparsity of the training graphs changes ([[xu2021how]], Figure 7(b)). The theorems of the first two sources are conditions on their own training graphs: the spanning condition of the max-readout theorem is a condition on the degrees of the training graphs, and the small-training-set condition of the MinAgg theorems is a condition on the graphs the training set must contain. On the harmonic task, [[ko2021learning]] instead put the condition on the architecture and the node features — every node carries the scalar feature $1$ and the pooling function is GNP — and prove the harmonic task in the NTK regime, while their finite-width experiment trains on Erdős–Rényi graphs of 20 to 30 nodes and tests on graphs of 50 to 100 nodes. The question this page asks is for a criterion that reads the relevant conditions off an arbitrary training set and predicts extrapolation to larger graphs.

**On the harmonic task, a pooling function that encodes the inverse and sum structure learns the target and extrapolates where basic pooling fails.** [[ko2021learning]] define [[Generalized norm-based pooling]] (GNP), a learnable norm-like pooling function that includes sum, mean, max and min as special cases. They prove that a one-layer GNN with GNP, trained with squared loss in the NTK regime when every node carries the scalar feature $1$, learns the [[Harmonic task|harmonic task]]:

![[A one-layer GNN with generalized norm-based pooling learns the harmonic task in the NTK regime]]

The negative counterpart shows that the same one-layer architecture with sum aggregation and max readout, which leaves the non-linearity to an MLP in the NTK regime, does not extrapolate the harmonic task:

![[GNNs with sum aggregation and max readout do not extrapolate the harmonic task]]

In finite-width experiments, a one-layer GIN with GNP, trained on Erdős–Rényi graphs of 20 to 30 nodes and tested on graphs of 50 to 100 nodes, keeps its harmonic-task test error low across five structured graph families where the basic pooling functions fail, and it is the only successful model among the pooling functions compared on the harmonic and inverse-node-count tasks (Section 4.2, Figure 1 and Table 1 of [[ko2021learning]]):

![[A GIN with generalized norm-based pooling extrapolates the harmonic task where basic pooling fails]]

## What a solution would have to show

A solution would have to state the criterion: a property of a training set of graphs — computed from the graphs themselves, before training — that says whether a network trained on it by gradient descent will learn a rule that holds on larger graphs. [[xu2021how]] and [[nerem2025graph]] each give one task's worth of such a condition and no more, and [[ko2021learning]] gives a third task's theorem under a condition on the architecture and node features, not on the statistics of the training graphs; the question this page asks is what none of the above gives:

- a criterion on the training graphs: [[xu2021how]] report that a max-readout GNN extrapolates the max degree when the max/min degrees of the training graphs are not restricted, and has higher errors when training graphs are 4-regular, cycles or ladder graphs (Figure 7);
- a prediction that runs both ways: it would have to say when the learned rule holds on larger graphs and when it does not, from the same statement, and the two directions would have to be testable on training sets that differ only in the statistics the criterion names;
- a statement that does not assume the target: the criterion would have to be stated on the training graphs alone, as the spanning condition of [[One-layer max-readout GNNs learn the max degree when the training features span R to the fourth]] is stated on the degrees of the training graphs, and not as a condition that only the proof of one theorem can check.

The conjecture above covers the case in which the architecture and the representation encode the non-linearity — the route [[ko2021learning]] take on the harmonic task with a learned pooling function — and the two theorems of [[nerem2025graph]] cover the case in which the training set is chosen to cover the cases of the proof. The question this page asks is about the case they leave open: an arbitrary training set, and the statistics of its graphs that decide the outcome.

## Approaches tried

**Encoding the non-linearity in the architecture or the input representation.** [[xu2021how]] propose the encoding as the answer to extrapolation and support it with a theorem and three experiments. The theorem is the max-readout result above, proved through the graph neural tangent kernel for a one-layer network with identical node features; the experiments compare max- and sum-pooling on the max degree task and min- and sum-pooling on the shortest-path task, and compare an original and an improved input representation on the $n$-body problem, in each case measuring the error on graphs or feature values outside the training support. The approach went as far as one proved instance and one hypothesis: the hypothesis is stated for a target and a neural network whose MLP modules can be replaced by linear functions to simulate the target, and asserts that there is a training set on which gradient descent with squared loss learns the target to any accuracy; the source proves the hypothesis only for the max degree task, with the theorem's condition on the training graphs and its regime of infinite width and gradient flow, and reports experiments on the max degree, shortest-path and $n$-body tasks.

**Choosing the training set to cover the cases of the proof.** [[nerem2025graph]] take the opposite route: the architecture is fixed — min-aggregation with ReLU-MLP updates — and the training set is chosen to force the algorithmic update. The theorems above prove that a training set containing the constructed small path graphs, together with a loss within a small tolerance of the sparsity-regularized minimum, forces $K$ Bellman-Ford steps on every graph; the experiments show that $L_1$-regularized gradient descent reaches that loss and that the test error stays low as the graphs grow from 100 to 1000 nodes. The approach went as far as a guarantee on every graph for one target, with the guarantee about the minimum of the regularized loss rather than about the optimizer, and the bound growing with the total number of reachable nodes in the training set; the source itself raises when low training loss guarantees out-of-distribution generalization for other tasks or architectures, and states no criterion of its own for which training sets suffice.

**Learning the pooling function that encodes the non-linearity.** [[ko2021learning]] replace the fixed pooling function with [[Generalized norm-based pooling]], whose learnable exponent can represent sum, mean, max and min, and prove that a one-layer GNN with GNP learns the [[Harmonic task|harmonic task]] in the NTK regime while the same architecture with sum aggregation and max readout does not. The finite-width experiment trains a one-layer GIN with GNP on Erdős–Rényi graphs of 20 to 30 nodes and reports that it extrapolates the harmonic task to graphs of 50 to 100 nodes, including five structured families, where the basic pooling functions fail. The approach goes as far as a proved instance for one target and one architecture in the NTK regime, plus experiments on graph-, node- and set-level tasks; it states no criterion on the training graphs, its theorem evaluates GNP at a chosen setting of its exponents, and it does not show that training GNP from data reaches that setting.
