---
type: concept
summary: "The boundary between ordered and chaotic signal propagation, where information travels deepest."
home: "[[Optimization]]"
prerequisites: ["[[Neural network Gaussian process]]"]
frameworks: ["[[Infinite-width limits]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In a wide random network at initialization, without dropout, the phase of the correlation between two inputs — whether it is pulled back to complete correlation or falls to a fixed point below it — is decided by the slope of the correlation map at complete correlation, the stretch factor; at the value one the depth over which that correlation survives diverges, and that boundary is the edge of chaos.

The **edge of chaos** is the boundary, in the plane of weight and bias variances, between the ordered phase of a wide random network at initialization, in which the signals of two inputs become more alike with depth, and the chaotic phase, in which they become decorrelated ([[poole2016exponential]]; [[schoenholz2017deep]]). It matters because depth is useful only if information about the input survives to the output: away from the boundary the distance of the correlation from its fixed point decays over a finite number of layers, and on the boundary that number diverges ([[The correlation depth scale diverges at the edge of chaos]]). The theory is a mean-field theory of untrained, fully connected networks with activations for which the variance recursion has a fixed point, and no dropout; it is not a statement about a trained network of the kind used in practice. Dropout is the case in which the edge disappears, and the page states that in Evidence and limits.

## Intuition

Take two inputs and pass both through the same random network. At each layer the pair is summarized by three second moments: the variances of the two pre-activations and their covariance. At large width the pre-activations are approximately Gaussian, so these moments determine the distribution at the next layer: the two variances each follow the same one-dimensional map, and the covariance follows a map of its own. Both variances reach the same fixed point after a few layers, and the correlation then follows a one-dimensional map,

$$c_{l+1} = F(c_l), \qquad F(1) = 1, \qquad F'(1) = \chi_1,$$

where $c_l$ is the correlation in layer $l$ and $\chi_1$ is the [[stretch factor]]. Complete correlation is always a fixed point: two identical inputs stay identical. What decides the phase is whether that fixed point is stable.

If $\chi_1 < 1$ the map pulls a correlation below one back up towards one, so two nearby inputs become more alike with depth: this is the ordered phase. If $\chi_1 > 1$ the fixed point is unstable and the correlation falls towards a second fixed point below one, so the two inputs become asymptotically decorrelated: this is the chaotic phase. At $\chi_1 = 1$ the fixed point is marginal, and the correlation neither returns to one nor runs away from it at an exponential rate.

> [!notation]
> - $F$ — the map that takes the correlation between two inputs in one layer to the correlation in the next.
> - $q_l$ — the variance of the pre-activations of one input in layer $l$.

The name stretch factor says what the number is. A small perturbation's squared norm is multiplied by $\chi_1$ on average per layer, so $\log \chi_1$ is twice the per-layer growth rate of its norm; the paper says $\log \chi_1$ is related to the Lyapunov exponent. The chaotic phase is therefore a phase of exponential sensitivity to the input, truncated at the finite depth of the network, which is why the source calls it transient chaos ([[poole2016exponential]], Section 3).

The ordered phase has its own failure: there the signals of different inputs converge to the same point, so two different inputs become indistinguishable in the hidden layers. The edge of chaos is the boundary between the phase in which the signals of different inputs converge and the phase in which they separate.

## The smallest model that shows it

The smallest model has no data, no loss and no training: it is a fully connected network of depth $L$ and width $m$, with weights drawn independently as $\mathcal{N}(0, \sigma_w^2/m)$ and biases as $\mathcal{N}(0, \sigma_b^2)$, and an activation $\varphi$ applied entrywise. The input is a vector, and the question is only what happens to it and to a second input as they pass through the layers ([[poole2016exponential]], Section 2; [[schoenholz2017deep]], Section 2). The two parameters are the weight variance and the bias variance, and the phase diagram is drawn in their plane.

The variance of one input follows the recursion

$$q_{l+1} = \sigma_w^2 \int \frac{\mathrm{e}^{-\zeta^2/2}}{\sqrt{2\pi}} \varphi\bigl(\sqrt{q_l}\,\zeta\bigr)^2 \, \mathrm{d}\zeta + \sigma_b^2,$$

which has a fixed point $q^\star$ ([[schoenholz2017deep]], Eq. (3)). The correlation of two inputs follows a map of the same kind, whose fixed point is $c^\star$.

![[Stretch factor]]

The variance maps to a fixed point $q^\star$, and the correlation maps to a fixed point $c^\star$. The stretch factor is the slope of the correlation map at complete correlation, and its value one is the candidate boundary. That it is the boundary, and that the boundary is a curve in the plane of the two variances, is the first statement:

![[The correlation of two inputs has an order-to-chaos transition at a stretch factor of one]]

For a hyperbolic tangent network and a fixed bias variance, the source describes the passage from the ordered phase through an intermediate regime with $0 < c^\star < 1$ to maximal decorrelation as the weight variance increases ([[poole2016exponential]], Section 3). In that regime the weights and the nonlinearities, which decorrelate inputs, compete with the biases, which correlate them, and the competition leads to a finite $c^\star$ (Section 3).

![[Correlation depth scale]]

The correlation depth scale turns the fixed point into a depth. Far from the edge it is short, and the correlation between two inputs reaches its fixed point within that many layers. On the edge it is infinite, and the correlation survives to any depth; that is the content of the next section.

## Formal statement

The formal statement of the edge of chaos is that the correlation depth scale diverges there.

![[The correlation depth scale diverges at the edge of chaos]]

In the ordered phase the scale is $\xi_c = -1/\log \chi_1$, which is positive and grows without bound as $\chi_1$ rises to one. The statement is asymptotic in depth: it says that the rate of the exponential approach vanishes, not that a network of a given depth has already reached its fixed point. At depth $L$ the distance to the fixed correlation is of order $\mathrm{e}^{-L/\xi_c}$, so it is not small when $L$ is not large compared with $\xi_c$, and the divergence says that no fixed depth is enough on the boundary.

The same boundary organizes the backward pass. In a network of constant width the signal that backpropagation carries is multiplied by the same stretch factor at every layer, so its depth scale is the negative reciprocal of $\log \chi_1$, and the ordered and chaotic phases become the regions of vanishing and exploding gradients:

![[Gradients vanish in the ordered phase and explode in the chaotic phase]]

The three regimes of the backward pass are exactly the three regimes of the forward pass: the ordered phase, the edge, and the chaotic phase. On the edge the gradient neither vanishes nor explodes over depth. The edge is therefore the initialization at which the backward signal is stable at any depth; the statement here is about a random network before training, not about a network that has been trained.

## Evidence and limits

The statements on this page are mean-field derivations, not theorems. The pre-activations are replaced by Gaussians with the covariance that the previous layer fixes, which is exact only in the limit of large width; the correlation map is then linearized about its fixed point, and the depth scales are the rates of that linearization ([[poole2016exponential]], Section 2 and Appendix A; [[schoenholz2017deep]], Section 3 and Appendices 7.1 and 7.2). Poole and colleagues check the maps against simulations of a hyperbolic tangent network with 1000 hidden units, and find the predicted length and correlation maps agree with the simulated ones ([[poole2016exponential]], Figures 1 and 2). Schoenholz and colleagues measure the depth scales by iterating the recursions themselves, and compare the predicted and measured scales over depths of order a hundred ([[schoenholz2017deep]], Section 3 and Figures 1 to 3).

The gradient statement is checked in a network of depth 240 and width 300, with a cross-entropy loss on MNIST and weight variances from 1 to 4. The measured gradient decays and grows exponentially, and the measured scale agrees with the prediction except close to the critical point, where the source attributes the deviation to finite width ([[schoenholz2017deep]], Section 4 and Figure 4).

The clearest limit of the theory is the condition that the variance recursion have a fixed point. The Schoenholz results need it explicitly: for a rectified linear unit the variance recursion need not have a fixed point at all, and the source says that the framework does not apply to such unbounded activations ([[schoenholz2017deep]], Section 6). A bounded activation is the case the sources use, and boundedness is enough for the fixed point ([[schoenholz2017deep]], Section 2). The theory is also stated for fully connected networks; the source says that structured weight matrices such as those of convolutional networks need a separate treatment (Section 6).

The edge of chaos is not robust to dropout. Even an infinitesimal amount of dropout removes the fixed point at complete correlation, and with it the critical line and the divergence of the depth scale:

![[Dropout destroys the order-to-chaos critical point]]

This is a limit of the whole picture, not a small correction: with dropout there is no edge of chaos to sit on, and the source does not expect the correlation depth scale to diverge; its Figure 3(c) shows none for the rates it plots ([[schoenholz2017deep]], Section 3.1 and Figure 3). The source uses this to argue that a theory which predicts a finite depth scale everywhere is needed, rather than one that assumes the network is at criticality ([[schoenholz2017deep]], Sections 1 and 3.1).

Two further limits follow from what the statements are about. They concern a random network at initialization, so they say nothing directly about the signal propagation of a trained network, and nothing about the loss landscape. And they concern the correlation of two inputs; the depth scale of the variance of a single input stays finite at the transition for a hyperbolic tangent network, so what survives to arbitrary depth is the distinction between inputs, not the size of one signal ([[schoenholz2017deep]], Section 3).

## Relation to other ideas

The transition is in depth, not in time. The page [[Chaos in recurrent networks]] states a transition between a fixed point and chaos in the activity of a random recurrent rate network; this page does not state a correspondence between the two, and the statements above say nothing about recurrent networks.

The mean-field machinery is the one described under [[Signal propagation at initialization]]. The variance and correlation maps are the recursions behind the kernel of the [[Neural network Gaussian process]] at initialization; the source notes that the correlation between two inputs is intimately related to that kernel, and that the cases in which the correlation survives the network are precisely those in which the associated Gaussian process is well defined ([[schoenholz2017deep]], Section 6).

The backward-pass statement is the depth-scale form of the phenomenon described under [[Vanishing and exploding gradients]]. The edge of chaos is the initialization at which that scale diverges, and the ordered and chaotic phases are the two ways in which a deep network can fail to carry a gradient. The source lists initializations that favour deep signal propagation — batch normalization, orthogonal matrix initialization, random walk initialization, composition kernels and residual architectures — among the earlier approaches to the problem ([[schoenholz2017deep]], Section 1). The page on [[Dynamical isometry]] states a related condition on the singular values of the input-output Jacobian, which this page does not connect to the stretch factor.

[[schoenholz2017deep]] is motivated by the trainability of very deep networks; [[poole2016exponential]] asks what functions a deep random network computes (Section 1). In the mean-field theory the edge of chaos is where the correlation depth scale diverges, and the statements above say what happens to signals and gradients there.
