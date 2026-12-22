---
type: paper
title: "Improved statistical and computational complexity of the mean-field Langevin dynamics under structured data"
authors: [Atsushi Nitanda, Kazusato Oko, Taiji Suzuki, Denny Wu]
year: 2024
venue: "International Conference on Learning Representations"
url: "https://proceedings.iclr.cc/paper_files/paper/2024/hash/c9e6ac15e689e06139d7b39e1667b165-Abstract-Conference.html"
summary: "Bounds the samples, width and steps that noisy gradient descent on a two-layer network in the mean-field scaling needs to learn a sparse parity, and shows that fewer suffice if the relevant input coordinates have larger scales."
review: draft
---

## What it shows

The label is the product of the signs of $q$ of the $d$ input coordinates. Each coordinate takes two values of opposite sign, and their sizes differ between coordinates. A two-layer network is trained by noisy gradient descent on a regularized logistic loss, the discrete form of the mean-field Langevin dynamics.

> [!notation]
> - $q$ — the number of coordinates in the parity.
> - $\Gamma$ — the sum over these coordinates of the inverse squares of their sizes. In the isotropic case every size is $1/\sqrt d$.

- **Theorem 1.** A number of samples of the order of $q\,\Gamma(\log q)^2$ over the target error suffices for the classification error. The bounds on the number of steps and on the width contain the factor $\exp(O(q\,\Gamma(\log q)^2))$. So they shrink if the coordinates of the parity are the large ones.
- **Theorem 2.** If the inputs are first transformed by an estimate of the covariance of the gradients, the quantity in this exponent no longer grows with the dimension, at the price of more samples.
- **Theorem 3.** For a covariance with a few large directions, kernel estimators need more samples than Theorem 1 asks for.

## Limits

- All bounds on the steps are upper bounds. They come from the noise and the regularization, through a logarithmic Sobolev inequality, and not from the time that a noiseless flow needs.
- The inputs are signs with scales, not Gaussian.
