---
type: paper
title: "Resurrecting the sigmoid in deep learning through dynamical isometry: theory and practice"
authors: [Jeffrey Pennington, Samuel S. Schoenholz, Surya Ganguli]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1711.04735"
summary: Computes the singular value distribution of the input-output Jacobian of deep random networks at large width, and shows that orthogonal initializations of sigmoidal networks stay well-conditioned with depth and learn fastest on CIFAR-10.
review: draft
---

> [!notation]
> - $\chi$ — the mean of the squared singular values of one layer's Jacobian factor in a random deep network at large width; the mean squared singular value of the whole input-output Jacobian is $\chi^L$.
> - $q^\star$ — the variance of the Gaussian limit of the pre-activations at the fixed point of the signal-propagation recursion.

## What it shows

- Reviews the signal-propagation quantity $\chi$ and states that the mean squared singular value of the whole input-output Jacobian is $\chi^L$, so that $\chi = 1$ is the critical line of initializations with neither vanishing nor exploding gradients, which separates the chaotic phase ($\chi > 1$, exploding gradients) from the ordered phase ($\chi < 1$, vanishing gradients) (Section 2.2).
- Computes the entire singular value density of the input-output Jacobian of deep networks in the large-width limit by free probability, for Gaussian and orthogonal weights and for linear, ReLU and hard-tanh networks (Sections 2.3 to 2.5).
- For Gaussian weights (Eq. (17)) the largest singular value squared of the input-output Jacobian grows exponentially if $\chi > 1$ and decays if $\chi < 1$, and even at criticality it grows linearly with the depth; the variance of the eigenvalue distribution likewise grows linearly with the depth (Sections 2.4, 2.5.1), so no Gaussian initialization achieves dynamical isometry.
- For orthogonal weights at criticality (Eq. (22)), ReLU networks have the largest singular value and the variance growing linearly with the depth, so dynamical isometry is unachievable, while orthogonal hard-tanh networks can make the prefactor of that linear growth arbitrarily small by moving along the critical line towards small pre-activation variance, and achieve dynamical isometry up to a given depth (Section 2.5.2).
- On CIFAR-10 with depth-200, width-400 networks trained with SGD, momentum, RMSProp or Adam at critically chosen initializations: the most isometric network, orthogonal tanh with small pre-activation variance, learns several orders of magnitude faster than the least isometric, a ReLU network, and the learning speed is strongly correlated with the largest Jacobian singular value at initialization (Section 3, Figures 4 and 5).
- For orthogonal tanh networks the optimal learning time grows as $O(\sqrt{L})$ in the depth and the optimal learning rate scales as $O(1/L)$, and dynamical isometry present at initialization persists into training (Section 3, Figures 5 and 6).

## Limits

- The spectrum of the input-output Jacobian is computed in the large-width limit and by a free-probability argument; the paper checks it against simulations of width 1000 (Figure 2) and states no finite-width theorems.
- The criticality analysis takes the pre-activation variance at its fixed point $q^\star$; the paper says this is a good approximation for large $L$ when the recursion approaches the fixed point in a few layers (Section 2.2, citing earlier work).
- The learning-speed results are experiments on CIFAR-10, three network classes (tanh with small and large weight variance, and ReLU), depth 200 and width 400, averaged over 30 network instantiations; they show a correlation between dynamical isometry and learning speed, not a theorem that isometry causes faster learning.
- The claim that a mean squared singular value of order one avoids exponential vanishing or explosion is stated as background, not proved in this paper: the Introduction attributes it to seminal work on appropriately-scaled Gaussian weights, and Section 2.2 states that the mean squared singular value of the input-output Jacobian is $\chi^L$ as shown in the earlier signal-propagation work the paper cites.
