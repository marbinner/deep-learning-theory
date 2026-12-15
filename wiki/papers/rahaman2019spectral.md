---
type: paper
title: "On the Spectral Bias of Neural Networks"
authors: [Nasim Rahaman, Aristide Baratin, Devansh Arpit, Felix Draxler, Min Lin, Fred A. Hamprecht, Yoshua Bengio, Aaron Courville]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning, PMLR 97:5301-5310"
arxiv: "1806.08734"
summary: Shows experimentally that ReLU networks learn low-frequency components of a target before high-frequency ones, derives their Fourier spectrum, and studies how the data manifold changes the order.
review: draft
---

## What it shows

- In a six-layer, 256-unit ReLU network trained on a sum of sinusoids of frequencies $5, 10, \dots, 50$, the normalized Fourier amplitudes at the lower frequencies rise first, whether the higher frequencies have equal or larger amplitudes.
- The same order appears on MNIST with low- and high-frequency noise added to the target, and with noise built from eigenfunctions of the Gaussian RBF kernel; the validation loss dips when the low-frequency signal has been fitted and the high-frequency noise has not.
- Lower-frequency components of a trained network are more robust to random perturbations of its parameters than higher-frequency components.
- A ReLU network's Fourier transform decays as a power of the frequency, with the decay rate set by the faces of its linear regions; the bound on the numerator grows with the Lipschitz constant, which the authors argue grows during training.
- On a flower-shaped data manifold, more petals make a high-frequency signal defined on the manifold easier to learn, because the embedding itself carries high frequencies.

## Limits

The training evidence is experimental; the spectral argument is a bound on the network's Fourier transform and an estimate of how its rate changes, not a proof that gradient descent orders the frequencies. The manifold analysis uses a stationary-phase approximation. The synthetic regression experiments use full-batch gradient descent with Adam and the MSE; the binary-classification experiment uses binary cross-entropy, and one ablation experiment names no loss.