---
type: concept
summary: Initializations whose input-output Jacobian has all singular values close to one, so that error signals back-propagate without any direction being stretched or shrunk, at any depth.
home: "[[Optimization]]"
prerequisites: ["[[Vanishing and exploding gradients]]", "[[Signal propagation at initialization]]"]
frameworks: ["[[Random matrix theory]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Dynamical isometry is the condition that every singular value of the input-output Jacobian of a deep network stays close to one at initialization, so that a back-propagated error vector keeps its norm and its direction at every depth; it is strictly stronger than the critical initialization on which the mean squared singular value is one, and [[pennington2017resurrecting]] compute when it is achievable and measure its effect on learning speed.

**Dynamical isometry** is a property of the initialization of a deep network: the [[Input-output Jacobian]] $J$, the derivative of the output with respect to the input, has every one of its singular values concentrated near $1$. The condition was named in the analysis of deep linear networks that [[saxe2013exact]] give, where an orthogonal initialization makes $J$ a product of orthogonal matrices and every singular value exactly one; [[pennington2017resurrecting]] compute the whole singular value distribution of $J$ for deep nonlinear networks at large width, and show that among the critical initializations — those with mean squared singular value one, the line between vanishing and exploding gradients — only orthogonal initialization of a sigmoidal network with a small enough pre-activation variance comes close to it, while ReLU networks and every Gaussian initialization fail. On CIFAR-10, the network class with the most isometry learns orders of magnitude faster than the least isometric one, at every optimizer tried.

The page sits in the train of signal propagation that [[Vanishing and exploding gradients]] and [[Signal propagation at initialization]] treat: those pages are about the mean of the squared singular value of one layer's Jacobian factor, $\chi$, and the depth over which signals survive; this page is about the whole spectrum of the product, and about what happens when the mean is one but the spectrum is not.

## Intuition

Back-propagation transports an error vector through the network by multiplying it with $J^\top$, layer by layer. A singular value of $J$ is the factor by which one direction of the input is stretched or shrunk by the forward map, and the same factor governs the backward map along the matching direction: a singular value above $1$ means some error directions are amplified on the way back, one below $1$ means some are attenuated. A network is *critical* when the mean of the squared singular values is one, so that a typical error vector keeps its norm on average; but the mean says nothing about the spread, and a critical network can have a few directions stretched by factors that grow with depth while the rest shrink, so that some errors are amplified enormously and others vanish.

Dynamical isometry closes that gap: every singular value near one means every direction is treated the same, error vectors keep their norms *and* the angles between them, and no direction is privileged on the way back. The source puts the two conditions side by side in its Introduction: the critical line "provides no guarantees on the worst case growth or shrinkage of an error vector", while under dynamical isometry "error information backpropagates faithfully and isometrically through the network".

The two quantities the source uses to measure the deviation are the largest singular value of $J$ and the variance of the eigenvalue distribution of $JJ^\top$: a Jacobian with both much larger than one is ill-conditioned, and the source expects the learning dynamics to be slow. Both are computed below for the ensembles the source takes.

## The smallest model that shows it

The smallest model in which dynamical isometry can be seen exactly is a deep linear network with square weight matrices, where $J$ is the product $W^{(L)} \cdots W^{(1)}$ of the layer matrices and there is no activation.

Take $L$ layers of width $m$ at the only critical initialization of the linear network, $\chi = 1$, which forces the weight scale to $1$ and the bias variance to $0$. Two ensembles separate at once:

- Draw every $W^{(l)}$ as a random orthogonal matrix. The product is orthogonal, so every singular value of $J$ is exactly $1$, at every depth: the initialization has dynamical isometry, exactly.
- Draw every $W^{(l)}$ with i.i.d. Gaussian entries of variance $1/m$. The mean squared singular value is still $1$, so the network is critical, but the spectrum spreads: the square of the largest singular value is $L^{-L}(L+1)^{L+1} \sim \mathrm{e} L$, growing linearly with the depth, and the variance of the eigenvalue distribution of $JJ^\top$ is $L$; both grow linearly with the depth, which the source reads as poor conditioning and the breakdown of dynamical isometry.

![[A deep linear network with orthogonal critical initialization has an orthogonal input-output Jacobian]]

This is the base case of the whole subject: the orthogonal initialization achieves the property exactly, the Gaussian one fails it at every depth, and the failure is in the spread of the spectrum, not in its mean. [[saxe2013exact]] report the learning consequence on MNIST: the learning time of a deep linear network grows with depth from the scaled Gaussian initialization but does not from a random orthogonal one ([[A random orthogonal initialization gives learning times that do not grow with depth]]), which is the observation [[pennington2017resurrecting]] build on.

The nonlinear case is not a small step from this one. The activation turns each layer's factor into a diagonal matrix of activation derivatives times a weight matrix, and the derivative of a rectified activation is zero on one side, so a fraction of the directions of $J$ is always killed; whether the surviving directions stay near one is the question the source answers by computation, not by the linear argument.

## Formal statement

The property itself is a definition, and the statements below are what [[pennington2017resurrecting]] prove about which initializations achieve it: the critical line, the two ensembles, the three activations, and the learning-speed consequence measured on CIFAR-10.

The object is the [[Input-output Jacobian]], defined in the source as the derivative of the output with respect to the input, a product of one diagonal matrix of activation derivatives times one weight matrix per layer. The critical line is the set of initializations on which the mean squared singular value of $J$ is $\chi^L = 1$ at every depth.

![[Dynamical isometry (definition)]]

The first theorem says that in the nonlinear setting the linear recipe does not survive: at critical initialization with Gaussian weights, the largest singular value of the ReLU network still grows linearly with the depth, so no critical Gaussian initialization keeps the Jacobian of the ReLU network well-conditioned.

![[A Gaussian initialization leaves the input-output Jacobian of a deep ReLU network ill-conditioned at depth]]

Orthogonal weights rescue the linear network and the hard-tanh network, but not ReLU: the rectifier's derivative is zero on half of the inputs at every scale, so a fixed fraction of the directions is always killed, and the prefactor of the linear growth of the largest singular value stays $1$. For the hard-tanh activation the fraction of units in the linear regime is a knob, tending to one as the pre-activation variance tends to zero: moving along the critical line towards small pre-activation variance drives it there, and the prefactor of the linear growth to an arbitrarily small number. The exact fractions and the error function appear in the theorem below.

![[A random orthogonal initialization has dynamical isometry in deep networks whose activation is almost entirely linear]]

Read the two theorems together: at criticality the largest singular value of the Gaussian-initialized ReLU network, and of every critical orthogonal ReLU network, grows linearly with the depth, while for the orthogonal hard-tanh network it grows linearly with a prefactor that the initialization can make arbitrarily small. Dynamical isometry up to a given depth is achievable exactly in the linear network, up to any fixed depth in the orthogonal hard-tanh network, and not at all in the ReLU network, nor in the Gaussian-initialized ReLU or hard-tanh networks.

The learning-speed consequence is an experiment, not a theorem: on CIFAR-10, among three critically initialized network classes of depth $200$ and width $400$ — tanh with small and large weight variance, and ReLU — the one with the largest Jacobian singular value closest to one learns orders of magnitude faster, and the ordering is robust across four optimizers.

![[On CIFAR-10 the most isometric of three critically initialized networks learns orders of magnitude faster]]

## Evidence and limits

No figure of the wiki plots the singular value spectrum of the input-output Jacobian against the depth, which is what this page is about; the page shows none.

The two theorems are computations in the large-width limit by free probability — the S-transform of the product of the layer matrices and the diagonal matrices of activation derivatives — with the pre-activations at their fixed point $q^\star$, which the source says is a good approximation for large depth when the signal-propagation recursion reaches the fixed point in a few layers. The source checks the computed spectra against simulations of width $1000$ (its Figure 2) and states no finite-width theorem. The formulas are asymptotics in the depth: "$s_{\max}^2$ grows linearly with the depth" is a statement about large $L$, and "dynamical isometry up to depth $L$" is a statement about a fixed depth with the prefactor made small enough, not about the limit $L \to \infty$.

The theory is about the shape of the Jacobian at initialization. What training does with it is measured, not proved: the source reports that in the orthogonal tanh networks it trains, the isometry present at initialization persists for some time into training, and that the initial $q^\star$ that best preserves it during training is a small nonzero value, not the smallest one, and that this same value gives the fastest learning and the best generalization (its Section 3, Figure 6).

The learning-speed evidence is a correlation measured on one dataset. The three network classes are trained at critically chosen initializations on CIFAR-10, averaged over $30$ instantiations, with the learning rate tuned by grid search for each class and optimizer; the most isometric class learns several orders of magnitude faster than the least, and the ordering persists across SGD, momentum, RMSProp and Adam. This shows that on these networks and this dataset the degree of isometry at initialization predicts the learning speed; it does not show that isometry causes faster learning in general, and the source itself describes the collapse of the learning-time curves onto a single one as intriguing rather than derived.

The activation matters as much as the ensemble. The source proves that the ReLU nonlinearity destroys the isometry the orthogonal linear networks have — the linear growth of the largest singular value is unavoidable for critical orthogonal ReLU networks, where the fraction of units in the linear regime is fixed — and that the smooth tanh used in the experiments is not the hard-tanh activation the theorem is proved for; the experiments are the source's evidence that the smooth activation behaves like the hard-tanh one.

What the page does not claim: that dynamical isometry is necessary for fast learning, or that it is achieved by the initializations used in practice. The source's own experiments find that in the class where isometry helps most, the choice of initialization has a much larger impact on learning speed than the choice of optimizer, and it leaves the extension of its methods to skip connections and convolutional architectures to future work.

## Relation to other ideas

[[Vanishing and exploding gradients]] is the mean-field side of the same object: it treats the mean of the squared singular value of one layer's factor, $\chi$, and the two phases it separates. Dynamical isometry is the condition on the whole spectrum at the critical line $\chi = 1$, where the mean is controlled but the spread is not; the two Jacobian theorems above are exactly the statements that at $\chi = 1$ the spread grows linearly with the depth for Gaussian weights and for ReLU, and can be made small for orthogonal hard-tanh weights.

[[Signal propagation at initialization]] supplies the machinery the theorems rest on: the recursion for the variance of the pre-activations at layer $l$, its fixed point, and the quantity $\chi$ whose critical line the theorems are stated on.

[[Initialization schemes]] is the practical question the theorems answer for one property: how to choose the weight variances. The source's answer for dynamical isometry is orthogonal weights on the critical line with a small pre-activation variance, and its negative answer for ReLU says no choice of Gaussian variances achieves the property at depth.

The learning-speed side connects to [[Learning dynamics of deep linear networks]], where [[saxe2013exact]] give the exact solutions in which the term was named, and to the orthogonal recurrent results of [[An orthogonal recurrent weight matrix keeps the back-propagated gradient from growing]], which bound the transported gradient in a recurrent network by the product of the activation derivatives alone.
