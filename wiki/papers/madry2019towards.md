---
type: paper
title: "Towards Deep Learning Models Resistant to Adversarial Attacks"
authors: [Aleksander Madry, Aleksandar Makelov, Ludwig Schmidt, Dimitris Tsipras, Adrian Vladu]
year: 2018
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1706.06083"
summary: Frames adversarial training as a saddle-point problem with projected gradient descent as the inner maximization, and reports that training against it makes convolutional networks on MNIST and CIFAR10 resistant to a range of attacks.
review: draft
---

## What it shows

- Frames adversarial robustness as a saddle-point problem — the expected worst-case loss over the perturbation set, minimized over the parameters — in which the inner maximization is the attack and the outer minimization the training, and reads every earlier attack and defense as an approximation of one of the two.
- Reports that the local maxima of the inner problem, found by projected gradient descent from many random starts, have well-concentrated loss values, and argues that projected gradient descent is a universal first-order adversary.
- Reports that training against a projected gradient descent adversary lets a small convolutional network on MNIST keep 93.2% accuracy under further projected gradient descent attacks at a perturbation radius of 0.3, where the standard-trained network falls to 6.4% under the fast gradient sign method.
- Reports on CIFAR10 that capacity matters: a wide ResNet trained against the adversary keeps 87.3% accuracy under a strong attack, and that a network trained only against fast gradient sign adversaries overfits to them and has no robustness against projected gradient descent at large radii.
- Reports that increasing capacity and training against a stronger adversary decrease the transferability of adversarial examples between independently trained networks.

## Limits

The robustness results are on MNIST and CIFAR10 with $\ell_\infty$-bounded adversaries; the paper says more comprehensive notions of perceptual similarity are future research. The claim that projected gradient descent is a universal first-order adversary is an experimental observation, not a theorem, and the paper notes that isolated maxima with much larger loss may exist. The guarantee of the saddle-point formulation holds only against the attacks in its perturbation set.
