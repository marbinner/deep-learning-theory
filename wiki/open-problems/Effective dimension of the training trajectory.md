---
type: open-problem
summary: "Can the dimension of the subspace explored by SGD bound test error after accounting for the cost of choosing that subspace from data?"
home: "[[Open problems]]"
prerequisites: ["[[Intrinsic dimension]]", "[[Compression bounds]]", "[[Hessian spectrum]]"]
status: open
review: draft
---

> [!open]
> Can the dimension of the subspace explored by SGD bound the test error of the trained network, once the cost of choosing that subspace from the training data is included in the complexity term?

SGD moves the $p$ parameters of a network through a $p$-dimensional parameter space, yet several measurements say that the motion is far from using all those directions. The gradient concentrates in a small subspace of the Hessian, the leading subspace of the Hessian changes little after early training, and principal component analysis of a training trajectory puts most of its variance in a few directions. The hope behind the question is that the dimension of such a subspace is the effective number of parameters that training has to determine, and that it can take the place of $p$ in a generalization bound.

This page collects what is known about the subspaces that SGD explores, the bounds that apply when a subspace is fixed in advance, and what a solution would have to supply.

> [!notation]
> - $r$ — the dimension of a linear subspace of the parameter space, called the subspace dimension in the text.
> - $P$ — the matrix whose $r$ columns form a basis of the subspace in the random-subspace parameterization $\theta = \theta_0 + P c$.
> - $c$ — the coordinates of the parameters in that subspace.

## The question

No paper states this question as a precise conjecture, so a solution would first have to make its terms precise. There are several objects that could be called the subspace explored by SGD, and they are not the same:

- the affine span of the iterates $\theta_0, \theta_1, \dots$ of a training run, or the principal subspace of their centered covariance;
- the top subspace of the Hessian at a point, spanned by the top $k$ eigenvectors for $k$ the number of classes, or the union of these subspaces along the trajectory;
- the bulk subspace orthogonal to the top one, or the span of the dominant part of the parameter trajectory;
- a fixed linear subspace in which the model is trained from the start, as in subspace training.

The distinction matters because the dimensions and the roles of these objects differ. [[song2024does]] shows that the top Hessian subspace contains most of the gradient but not the part of the update that decreases the loss, while its orthogonal complement contains the part that does; the two subspaces have dimensions $k$ and $p-k$ respectively. The same paper shows with a two-dimensional ill-conditioned quadratic that the top Hessian subspace and the subspace spanned by the iterates can point in different directions (Section 4.2).

One more number is easily taken for these and is not a dimension of a subspace: the size of the smallest state that determines its own future during training. Such a state is a set of functions of the parameters, in general not linear ones. For two linear layers, and for models that are one quadratic form summed over units, there is such a state whose size does not depend on the width ([[Gradient flow on two linear layers closes on the neuron covariance at every width]], [[Minibatch SGD on a neural quadratic form closes on two moments of its units]]). The parameters themselves can still move in many directions. That question is on [[Closure of training on a small state]].

The question has two sides. One is whether the dimension of a chosen subspace is small for real training runs, and what determines it. The other is the cost of choosing the subspace from the training sample. In this page's formulation, an unconstrained subspace of dimension $r$ in $\mathbb{R}^p$ needs of order $rp$ numbers to specify, and selecting the subspace from the training data makes its description part of the information used to choose the model. The question asks whether a test-error bound can remain non-vacuous once the bits needed to specify a data-selected subspace are counted, or whether it fails and why.

## What is known

### The top Hessian subspace carries the gradient

Gur-Ari, Roberts and Dyer observed on MNIST and CIFAR-10 that after a short period of SGD the gradient lies mostly in the subspace spanned by the top $k$ Hessian eigenvectors, whose dimension is the number of classes ([[gurari2018gradient]]).

![[Gradient concentrates in the top Hessian subspace]]

The top subspace also changes little during training: once training has run for about 100 steps, the overlap between the top subspace at an early step and at a much later step stays significant, while the subspace of the next $k$ eigenvectors decays quickly.

![[The top Hessian subspace is nearly fixed during training]]

Together these observations are the empirical basis for saying that gradient descent happens in a tiny subspace. They are measurements of the direction of the gradient and of the stability of the top Hessian eigenvectors. They do not measure the dimension of the affine span of the iterates, and they do not bound the test error of the trained network ([[gurari2018gradient]], Sections 2 and 4).

### Alignment with the dominant subspace does not locate the learning

Song, Ahn and Yun tested whether training can be carried out in the top Hessian subspace, which they call the dominant subspace, and in its orthogonal complement, the bulk subspace, by projecting every SGD update onto one of the two ([[song2024does]]).

![[Projecting SGD out of the dominant Hessian subspace leaves training as effective]]

In the gradient-flow regime, projecting onto the dominant subspace (Dom-SGD) fails to decrease the training loss further and can slowly increase it, while projecting onto the bulk subspace (Bulk-SGD) decreases the training loss as effectively as SGD even though most of the gradient has been removed. The paper also traces the alignment with the dominant subspace to the stochastic noise of SGD:

![[Gradient alignment with the dominant Hessian subspace disappears under full-batch gradient descent]]

In the gradient-flow regime, the alignment disappears as soon as the optimizer is switched from SGD to full-batch gradient descent, and it returns when the optimizer is switched back; increasing injected noise or reducing the batch size increases it ([[song2024does]], Sections 4.1 and D.4). A two-dimensional ill-conditioned quadratic reproduces the behavior: the iterates remain near the flat axis, and a slight departure from that axis makes the gradient point along the steep axis (Section 4.2). The test-accuracy experiment that the paper reports is preliminary and on one dataset and architecture:

![[Bulk-SGD matches the test accuracy of SGD while Dom-SGD fails]]

The paper reports that the update projected onto the dominant subspace (Dom-SGD) failed to decrease the training loss and could slowly increase it, while the update in the complementary bulk subspace of dimension $p-k$ decreased the loss (Sections 3.2 and 3.3). It states that it focuses on optimization and leaves the implications of these results to generalization as future work (Section 7, Discussion). It gives no bound in terms of either dimension.

### A fixed subspace can be counted in a compression bound

Li et al. measured an *intrinsic dimension* by training a network in a random affine subspace $\theta = \theta_0 + P c$ of dimension $r$, with the initialization $\theta_0$ and the projection matrix $P$ fixed, and finding the dimension at which validation accuracy reaches 90 percent of directly trained accuracy ([[li2018measuring]]). On MNIST, a fully connected network with 199,210 parameters reaches that accuracy at $r \approx 750$, 0.4 percent of the parameter count.

![[A fully connected MNIST classifier reaches 90 percent accuracy in a random subspace of 750 parameters]]

The random subspace is not selected from the training trajectory or tuned to the data: the columns of $P$ are random and frozen, and only the $r$ coordinates $c$ are trained ([[li2018measuring]], Section 2.1). This is the same construction as [[Random linear subspace training]], which uses a fixed random subspace for model compression. The fixed choice of subspace is what allows the description length of the trained model to count the coordinates and not the basis.

A compression bound makes the accounting explicit. Arora et al. prove that a classifier which agrees on the training set with a member of a class of $q$ discrete parameters, each with at most $r$ values, has test error bounded by its training margin loss plus a term of order $\sqrt{q \log r / n}$, provided the class is fixed before the training sample is seen ([[arora2018stronger]]).

![[A compressible classifier generalizes]]

The theorem is stated for a class fixed before the training sample is seen; [[The compressed class is fixed before the training sample is seen]] explains why that condition is needed: if the class could depend on the sample, one could take the singleton of the trained classifier and the bound would be vacuous. For a random or otherwise data-independent subspace the basis is fixed as part of the setup and does not cost bits per model, while the compressed size of the trained model still counts the quantized coordinates, the codebook, the empirical probabilities of the quantization levels and a few extra bits for the subspace dimension and other hyperparameters ([[lotfi2022compression]], Section 4.2). The theorem also bounds the compressed classifier and not the originally trained classifier, unless the two are shown to agree off the training set ([[arora2018stronger]], Remark after Theorem 2.1).

### Subspaces chosen from the trajectory

When the subspace is extracted from the training dynamics, it becomes data-dependent. Li et al. propose dynamic linear dimensionality reduction (DLDR), which samples parameter vectors along a training trajectory, centers them, and takes the leading principal directions as an orthonormal basis of a subspace of chosen dimension ([[li2023low]]).

![[ResNet8 on CIFAR-10 reaches full-training accuracy in a 15-dimensional trajectory subspace]]

On CIFAR-10 with ResNet8, a 15-dimensional subspace extracted from 30 epochs of SGD by DLDR reaches 85.18 percent test accuracy when training in the subspace from scratch, compared with 83.84 percent for full-parameter SGD ([[li2023low]], Section 3.3 and Table 1). This shows that a data-chosen subspace can be very small while still supporting training. The paper reports no test-error bound and does not report a description length of the subspace.

A further warning comes from the study of PCA applied to training trajectories. Antognini and Sohl-Dickstein prove that for a random walk in a high-dimensional flat space, the variance explained by the $k$-th PCA component falls as $6/(\pi^2 k^2)$ in the long-trajectory limit: the first component explains about 60 percent of the variance, the first two about 80 percent, the first 12 about 95 percent and the first 66 about 99 percent ([[antognini2018pca]], Section 2.2, Eq. 12).

Antognini and Sohl-Dickstein also report that the PCA variance distribution of a linear model trained on CIFAR-10 resembles an Ornstein-Uhlenbeck process, that of a ResNet-50-v2 trained on ImageNet resembles a random walk with drift, and that the PCA-projected trajectories of the network qualitatively resemble those of high-dimensional random walks ([[antognini2018pca]], Sections 4 and 6). They draw no conclusion from this resemblance about test error or the dimension needed to generalize.

### How many dimensions a path needs

```widget
id: dimensions-of-a-training-path
caption: Measured dimensions of the path of one small two-layer network trained by gradient flow, at each number of correct digits, for the hyperbolic tangent and for the ReLU, with the bound for the hyperbolic tangent. The bound uses a region of complex training times that was computed numerically. It is a measurement on one training set with $32$ examples and does not concern the test error.
```

For gradient flow and gradient descent with small steps there is now a bound on the first object of the list above, the affine span of the iterates up to a fixed error. It is an original result of this wiki that no person has checked: [[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions]]. It bounds the dimension by a property of the run in time: the number of radii of convergence that fit into the training time, multiplied by the number of correct digits. The width does not enter this bound for the networks in its part 3, for deep ones up to a time in proportion to the width. It is an upper bound, and how large the dimension is for a given network it does not say. For networks the result needs an activation that is bounded and holomorphic in a strip. A path of SGD with fresh noise in every step has no such bound, as the random walk of [[antognini2018pca]] shows.

A simple example shows what the dimension alone cannot do. Gradient flow from zero on a linear model with at most $d$ orthonormal inputs runs along a straight line to weights that fit all labels, true or random. So a path of dimension one can end at any test error, and a bound on the test error has to contain more than the dimension, for example the cost of describing the subspace, which here is a single direction in $\mathbb{R}^p$ that depends on the labels. In the experiment behind the theorem $13$ principal components are enough for the path of a two-layer network on the labels of a small network and $16$ on random labels, at an accuracy of $10^{-4}$ of the extent of the path.

## What a solution would have to show

A solution would have to supply a precise definition, an accounting of the subspace's description length, and a statement that connects the subspace to test error rather than to the geometry of the gradient alone.

**A definition of the explored subspace and its dimension.** The solution must say which subspace it means: the affine span or PCA subspace of the iterates, the top Hessian subspace, the bulk subspace, a fixed training subspace, or a subspace produced by a stated selection procedure. It must state whether the dimension $r$ is fixed in advance or depends on the training data and the random seed, and how it is estimated. This is not a formality: the top Hessian subspace has dimension equal to the number of classes and the bulk subspace has dimension $p-k$, yet [[song2024does]] shows that training loss decreases in the second and not the first, and [[antognini2018pca]] shows that PCA dimension can be small for a random walk with no learning. A bound stated for one definition says nothing about the others until a relation between them is proved.

**A description length that includes choosing the subspace.** If the trained network is reconstructed from a subspace selected from the training sample and from coordinates in it, a solution would have to state what the description of the model consists of and to count the bits that specify both the subspace and the coordinates in it, not only the bits of the $r$ coordinates. A solution could take one of two routes:

- Restrict the subspace to be fixed before the training sample is seen, as in [[Random linear subspace training]], and apply a compression or PAC-Bayes bound in which the basis does not have to be stored per model. This is what [[lotfi2022compression]] does for random linear subspaces and quantization, obtaining non-vacuous PAC-Bayes bounds on image tasks with data-independent priors; the subspace is part of the fixed construction, and the compressed size counts the quantized coordinates, the codebook, the empirical probabilities of the quantization levels and a few bits for the subspace dimension and other hyperparameters (Section 4.2). Li et al. report the analogous compression of a random-subspace solution to two random seeds and 750 numbers on MNIST ([[li2018measuring]], Section 3.1).
- Allow the subspace to be selected from data and count the bits that specify both the subspace and the coordinates in a sample-compression, compression, or PAC-Bayes bound. This requires a prior or code over data-dependent subspaces, or a union bound over a family of candidate subspaces; the condition [[The compressed class is fixed before the training sample is seen]] cannot simply be dropped, because a class chosen after seeing the sample can place all its mass on the trained model. The bound also has to reach the trained classifier itself rather than only a compressed approximation of it, or prove that the approximation agrees with the trained classifier on all inputs ([[arora2018stronger]], Remark after Theorem 2.1). Whether the resulting complexity term can be non-vacuous is the crux of the question: for a subspace with a dense basis in $\mathbb{R}^p$, the cost of specifying the basis grows with both $r$ and $p$, so a non-vacuous answer would need a description length that stays small for the chosen subspace, or a much smaller $r$, or a theorem that does not require encoding the basis entry by entry.

**A connection from the subspace to generalization, not only to gradients.** Because [[antognini2018pca]] shows that a random walk's trajectory has a low-dimensional PCA appearance and because [[gurari2018gradient]] and [[song2024does]] measure the direction of the gradient rather than test error, a solution has to relate the chosen dimension to the trained network's margin or loss and to its test error. Either direction would settle the question: a theorem that gives a non-vacuous test-error bound in terms of $r$ and the subspace description length under stated conditions on data, target, architecture, initialization, objective, algorithm and regime; or a counterexample showing that no such bound in terms of dimension alone can hold, for example because a data-dependent subspace of low dimension can fit random labels or because two runs with the same trajectory dimension have very different test error.

**An empirical test that separates learning from noise.** The existing measurements suggest experiments that a precise answer would need: extract the trajectory subspace for the same architecture and optimizer on true labels and on randomized labels, and compare its dimension and the description length needed to reconstruct it; compare the dimension of the dominant Hessian subspace, the bulk subspace and the affine span of the iterates along the same run; and evaluate whether a compression bound that charges for the data-dependent subspace remains non-vacuous at sample sizes used in practice.

## Approaches tried

**The top Hessian subspace.** [[gurari2018gradient]] measured the fraction of the gradient in the top-$k$ Hessian subspace and the overlap of that subspace over training on MNIST and CIFAR-10, finding rapid concentration and approximate preservation, and gave a solvable softmax model of the effect. The work stops at empirical observation and a local linear argument; it does not define the affine subspace of the trajectory, does not give a test-error bound, and does not consider the cost of specifying the subspace (Sections 2 and 4).

**Projecting updates onto the dominant or bulk subspace.** [[song2024does]] tested whether networks can train in the dominant Hessian subspace and found that projecting updates onto it stops training, while projecting them onto the bulk subspace is as effective as SGD. It attributes the gradient alignment to SGD noise and includes a preliminary test-accuracy experiment on MNIST in which Bulk-SGD beats Dom-SGD. The work stops at empirical training-loss and test-accuracy observations plus a quadratic model; it does not give a generalization bound or count the cost of specifying a subspace, and its test-accuracy evidence is limited to one setting (Appendix H).

**Random-subspace intrinsic dimension and compression bounds.** [[li2018measuring]] introduced the random-subspace procedure and measured an intrinsic dimension of about 750 for an MNIST multilayer perceptron, and noted that the solution can be stored as two random seeds and the 750 trained coordinates. [[arora2018stronger]] gives a compression bound whose complexity term counts discrete parameters of a class fixed before the training sample is seen, and [[lotfi2022compression]] turns a fixed random subspace and quantization into non-vacuous PAC-Bayes bounds on image tasks with data-independent priors, counting the quantized coordinates, codebook, level probabilities and a few bits for the subspace dimension and hyperparameters. These works show that a fixed or random subspace can be counted cheaply; they do not treat a subspace selected from the training trajectory, do not pay for choosing the basis from the data, and the compression theorem bounds the compressed classifier rather than the originally trained one ([[arora2018stronger]], Remark after Theorem 2.1).

**Trajectory PCA and DLDR.** [[li2023low]] extracts a low-dimensional subspace by PCA of sampled parameters along a training trajectory and reports that 15-dimensional P-SGD matches or exceeds full-parameter ResNet8 on CIFAR-10, and that 40-dimensional P-SGD matches full training across 11 larger architectures on CIFAR-100 (Section 5.2). Its quasi-Newton method P-BFGS uses 40-dimensional subspaces on CIFAR-10 and CIFAR-100 and a 120-dimensional subspace on ImageNet, matching full SGD accuracy at lower wall-clock time (Section 5.3). The work demonstrates that data-chosen subspaces can be tiny and supportive of good test accuracy, but it gives no test-error bound, does not count the description length of the subspace, and stops at empirical accuracy. [[antognini2018pca]] shows that PCA of high-dimensional random walks has the same low-dimensional appearance and that neural-network PCA trajectories resemble random walks.

**A bound on the dimension from complex times.** [[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions]] bounds the distance of the whole path from a subspace for analytic networks trained by gradient flow, by continuing the path to complex training times. It is about the weights only. It says nothing about test error, and its explicit constants for networks are far too large to be used in a bound.

**What has not been done.** No cited paper states a theorem that bounds the test error of a network trained by SGD in terms of the dimension of its trajectory subspace after charging for the subspace's description length, and no cited paper provides a counterexample showing that such a bound is impossible. A bound by the dimension alone is impossible by the example of the straight line above. The results above supply the empirical phenomena that motivate the question and the compression machinery for the data-independent case; the data-dependent accounting and its connection to the trained classifier remain open.
