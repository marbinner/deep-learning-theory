---
type: concept
summary: "Workers that take several local steps of SGD between rounds of averaging, and what is known of their convergence and of the cost of their rare communication."
home: "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Convex optimization basics]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Taking several local SGD steps between rounds of averaging can cut the number of communication rounds by up to a factor of the square root of the number of steps without costing anything in the rate when the workers share one objective, and it provably slows down when their local objectives differ enough.

Training a model on data that stay on many machines makes communication, not computation, the scarce resource: a round of averaging costs bandwidth and latency, while a local gradient step costs only the work of one device. **Local SGD** and **federated averaging** therefore let each worker take several steps on its own copy of the model before the copies are averaged. The two names cover the same idea at different levels of detail: local SGD is the iteration with a fixed number of steps between synchronizations, and federated averaging adds a server that selects a fraction of the clients each round and weights their models by their numbers of examples. The question the theory answers is whether the local steps are free: whether a run that communicates $h$ times less often still converges as fast as one that averages every step, where $h$ is the number of local steps between two synchronizations.

The answer splits in two. When every worker draws from the same data distribution, the local steps cost nothing in the convergence rate, and the rate is that of minibatch SGD with a batch as large as all the workers' minibatches together ([[stich2019local]]). When each worker has its own objective, the local steps are not free: the workers' copies move towards their own objectives, and the source of that movement, called client drift, slows the run down unless the objectives are very similar ([[woodworth2020minibatch]], [[karimireddy2020scaffold]]).

## Intuition

Averaging the copies of the model is what makes the local steps safe. Each worker's stochastic gradient is an unbiased estimate of the gradient of the same objective, so the average of the workers' gradients at the same point is an estimate with $1/J$ of the variance, exactly as a minibatch $J$ times larger would give; this is the variance reduction that parallel SGD already has. The local steps break the "at the same point" part: after one worker has moved, its next gradient is evaluated at a different point from its neighbour's, and the average of gradients at different points is not the gradient at any one of them. The gap between the workers' copies is what the analysis has to control, and the gap grows with the number of steps between synchronizations and with the size of the gradients.

When the objectives differ, the same mechanism has a second effect. Each worker's copy is pulled towards the minimizer of that worker's own objective, and averaging the copies then lands near the average of those minimizers rather than at the minimizer of the average objective. The two coincide only when the local objectives share a minimizer. This is the client drift that [[karimireddy2020scaffold]] describe: the local updates are not wrong for the local problem, but the problem they solve is not the one the run is supposed to solve.

## The smallest model that shows it

The drift needs at least two clients, and the smallest setting in which the sources show it is the one of the simulated experiments of [[karimireddy2020scaffold]]: two quadratic objectives, full-batch gradients, and no client sampling (Section 7.1). Each client's local update moves towards the minimizer of that client's own objective, so the update that the server receives moves towards the average of the clients' optima rather than towards the minimizer of the average objective; the source draws this for two clients and three local steps in its Figure 1 (Section 3.2).

The drift needs the objectives to differ. [[woodworth2020minibatch]] measures the disagreement of the local gradients at a minimizer, and the measure is zero when all the local objectives share a minimizer (Section 2). Homogeneous objectives have the measure zero, and the measure can also be zero when the objectives coincide only at the minimizer, since their gradients elsewhere may differ. When they differ, the source of the simulated experiments explains the slowdown by the drift growing with the number of local steps: it reports that federated averaging gets slower as the number of local steps grows on dissimilar clients, and that with small heterogeneity it can be competitive with SGD (Section 7.2).

## Formal statement

The algorithms first. [[Federated averaging (definition)|Federated averaging]] is the version with a server, a client fraction, and a weighted average; [[Local SGD (definition)|local SGD]] is the version with a fixed gap between synchronizations, and the two coincide when every client is selected, every client holds the same number of examples and each takes one epoch.

![[Federated averaging (definition)]]

The central positive result is that, on a smooth strongly convex objective and with all workers drawing from the same training set, the gap costs nothing in the rate. The bound is the one of minibatch SGD in the number of gradient evaluations, and it holds as long as the gap grows no faster than the square root of the steps per worker.

![[Local SGD at a bounded gap converges at the minibatch rate]]

The central negative result is that this is not true when the workers' objectives differ. For convex objectives, the worst case over objectives with a given amount of disagreement has a suboptimality that grows with the disagreement, and the number of local steps does not reduce it.

![[Local SGD is slower than minibatch SGD on sufficiently heterogeneous data]]

The experiments that made the method popular are on deep networks on image and language data, where neither the strong convexity nor the identical objectives of the theorems hold. On CIFAR-10, federated averaging reached a target accuracy in far fewer rounds than SGD trained on the whole training set.

![[Federated averaging reaches a target accuracy in far fewer rounds than SGD]]

## Evidence and limits

The convergence guarantee for local SGD is a theorem about strongly convex smooth objectives ([[stich2019local]]), and the source does not claim it for the non-convex objectives of deep networks. Both the rate and the condition on the gap are asymptotic in the number of steps, and the source does not optimize its constants. The guarantee also assumes that every worker's stochastic gradient is an unbiased estimate of the gradient of the same objective, which is exactly the assumption that fails in the federated setting that motivates the method ([[woodworth2020minibatch]]).

The negative result is a statement about the worst case over convex objectives, not about every heterogeneous problem: it exhibits objectives on which local SGD is slow, and it says that no number of local steps removes the slowdown in that class. Its companion experiment, binary logistic regression on MNIST with machines that hold different mixtures of tasks, finds local SGD worse than minibatch SGD unless the disagreement is very small and the number of local steps large ([[woodworth2020minibatch]]). Minibatch SGD's own bound contains no measure of disagreement, which is why the comparison goes against local SGD in that regime.

The empirical evidence is mixed: the gain from local computation is smaller when the clients' data are not IID ([[mcmahan2017communication]]).

![[Federated averaging gains less on non-IID client data]]

The source also conjectures that model averaging acts as a regularizer, similar to dropout, and reports no test of the conjecture ([[mcmahan2017communication]]).

What none of the sources show is a rate for local SGD itself on the non-convex objectives of deep networks that needs neither strong convexity nor a bound on the disagreement. The paper that introduced the method proves no convergence rate at all ([[mcmahan2017communication]]); the analyses of local SGD on its own are for convex or strongly convex objectives ([[stich2019local]], [[woodworth2020minibatch]]); and the correction that removes the dependence on disagreement is a different algorithm, analysed for smooth objectives with bounded variance rather than for the networks that the experiments train ([[karimireddy2020scaffold]]).

## Relation to other ideas

Local SGD is [[Stochastic gradient descent]] with the averaging of parallel workers inserted between blocks of steps. Its endpoint at a gap of one step is parallel or minibatch SGD, the baseline against which its communication cost is measured; its other endpoint, one synchronization at the end of the run, is one-shot averaging, and the source of the positive result says that its theorem does not cover that case ([[stich2019local]]). Both endpoints are instances of the same definition, and the gap interpolates between them.

The quantity that the method reduces is the number of [[Communication rounds]]. Reducing it is not the same as reducing the number of gradient steps: federated averaging takes the same number of steps as SGD on the same examples, and the trade is between the two costs, which is why the comparison is made in rounds at a fixed number of local steps.

When the clients' objectives differ, the drift in the worked example is what [[karimireddy2020scaffold]] call client drift. Their correction adds to each local gradient the difference between a control variate kept by the server and one kept by the client, so that the local update imitates a gradient of the average objective; with zero control variates their algorithm is federated averaging. The analyses of that correction and of local SGD share the assumption that the local updates are smooth and that the stochastic gradients have bounded variance, and they differ in whether they need a bound on how far the local objectives can be from each other.

Whether local steps help in a deep network, and how many should be taken, is not settled by the results on this page. The positive theorem needs strong convexity and one shared objective; the negative construction needs convex local objectives and enough disagreement; and the experiments lie between the two, with the number of local epochs tuned rather than derived.
