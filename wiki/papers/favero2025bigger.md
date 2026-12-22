---
type: paper
title: "Bigger Isn't Always Memorizing: Early Stopping Overparameterized Diffusion Models"
authors: [Alessandro Favero, Antonio Sclocchi, Matthieu Wyart]
year: 2026
venue: "Transactions on Machine Learning Research"
arxiv: "2505.16959"
summary: "Shows on images, text and a synthetic grammar that large diffusion models generalize before they copy, with a copying time roughly proportional to the size of the training set, and gives a spectral argument for kernels."
review: draft
---

## What it shows

- U-Nets with half a billion parameters, trained on 2,048 to 16,384 images of CIFAR-10, lower the training and the validation loss together at first. The losses separate after a number of steps roughly proportional to the number of images. Copies of training images appear only after that (Section 3.1, Figure 1; Appendix D).
- A masked diffusion language model shows the same on 64 to 1,024 sequences of text (Section 3.2, Figure 3; Appendix E). So does a text-to-image model that is fine-tuned on small sets of captioned images (Appendix C).
- Two models trained on disjoint sets of 2,048 faces generate nearly the same images from the same noise until they start to copy. Then they drift apart (Section 3.1, Figure 2).
- For a kernel that depends on the distance of its two inputs, the directions localized at one training point have eigenvalues of order $1/n$ on average, at a low noise level (Section 4, Proposition 1; Appendix G, Proposition 2).
- On strings of a [[random hierarchy model]], with enough training strings the model learns all rules before it copies. With fewer it learns only the rules of the lower levels, and satisfies the others only by copying (Section 5, Figures 4 and 5).

## Limits

- The proposition is about a weighted average of eigenvalues. The paper calls its inverse a proxy for the time at which copying starts, and gives no theorem on that time or on generated samples (Appendix G).
- That the learning time does not depend on $n$ is argued from the concentration of the leading eigenvalues and not proved (Section 4).
- The kernel is fixed, so the calculation has no feature learning. In networks with one hidden layer that do learn features, the paper measures the same dependence on $n$ and on the noise (Appendix G.4).
- The start of copying is taken to be the time at which the validation and the training loss separate. In the figures the copies themselves are seen later, by a factor of two to four. The fitted exponents of that time are near one, 1.11 for images and 0.96 for text.
