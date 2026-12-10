---
type: paper
title: "The jamming transition as a paradigm to understand the loss landscape of deep neural networks"
aliases: [geiger2019jamming, jamming of deep networks]
summary: Predicts and tests empirically that the training loss landscape of a fully connected network undergoes a jamming transition as the number of training examples per parameter is reduced.
authors: ["Mario Geiger", "Stefano Spigler", "Stéphane d'Ascoli", "Levent Sagun", "Marco Baity-Jesi", "Giulio Biroli", "Matthieu Wyart"]
year: 2019
venue: "Physical Review E 100, 012115"
arxiv: "1809.09349"
doi: 10.1103/PhysRevE.100.012115
url: https://arxiv.org/abs/1809.09349
review: draft
---

This paper studies the training loss landscape of fully connected networks at global minima. The authors argue that the transition between the regime where the network fits all of its training data and the regime where it cannot belongs to the universality class of jamming, the packing transition of repulsive particles, and that the transition controls the absence of poor minima of the loss. [[spigler2020jamming]] is the companion theoretical paper that predicts the constant governing the location of the transition.

## What it shows

The authors predict and test empirically that a fully connected deep network undergoes a jamming transition as the ratio of training examples to parameters grows. The transition sits at $N^\star$, the number of parameters at which the loss obtained after training approaches zero as $N$ is increased; for random data, $N^\star$ is proportional to the number of training examples $P$, and its location is independent of the depth $L$ and of the input dimension $d$, in both the random data and the MNIST experiments. As the transition is crossed, the fraction of unsatisfied training examples $N_\Delta/N$ jumps discontinuously, from essentially zero on the fitted side to about $0.75$ just above it. The Hessian splits into a term from the unsatisfied examples and a term proportional to the loss; the spectrum of the second part is symmetric, the spectrum of the first part has a delta peak at zero of weight $N-N_\Delta$ followed by a gap and a continuous part, and the total Hessian shows negative eigenvalues that the cusps of the activation function can stabilize. The distribution of positive overlaps follows a power law with an exponent $\vartheta \approx 0.3$, which differs from the sphere exponent $0.42311\ldots$; the source says there is no theory yet that explains the exponents for deep networks, and the distribution of negative overlaps follows a power law with an exponent $\gamma \approx 0.2$ at random data, tentatively $0.25$ at the MNIST transition. The MNIST experiments show a transition at a smaller $N^\star$ than the random data. The companion paper [[spigler2020jamming]] shows that the test error has a cusp at $N \approx N^\star(P)$ that early stopping erases.

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.
> - $C_0$ — the fraction of negative eigenvalues of the second part of the Hessian of the loss.
> - $c$ — an index: the number of directions in parameter space along which the loss has a cusp is $N_c$.
> - $H_{\mathrm{0}}$ — the first part of the Hessian, the sum over unsatisfied examples of the outer product of the gradient of the overlap with itself.
> - $H_{\mathrm{p}}$ — the second part of the Hessian, the sum over unsatisfied examples of the overlap times the Hessian of the output.
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the hinge loss asks of every example; the paper fixes it to $1/2$.
> - $\vartheta$ — the exponent of the power law of the distribution of positive overlaps.
> - $\gamma$ — the exponent of the power law of the gap distribution.
> - $h$ — the width: the number of neurons in each hidden layer.

## Limits

The statements are stated for fully connected networks trained to global minima with the hinge or cross-entropy losses. The claim that the dynamics does not get stuck in poor minima is heuristic: the authors suppose that gradient descent with proper initialization reaches a global minimum at large $N$ and a positive loss at small $N$, and derive the consequence of that assumption. The transition point itself is located empirically, not proved, and the identification of the gap exponent with the sphere universality class is tentative for the image data.
