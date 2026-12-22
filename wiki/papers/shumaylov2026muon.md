---
type: paper
title: "Muon is Not That Special: Random or Inverted Spectra Work Just as Well"
authors: ["Zakhar Shumaylov", "Nathaël Da Costa", "Peter Zaika", "Bálint Mucsányi", "Alex Massucco", "Yoav Gelberg", "Carola-Bibiane Schönlieb", "Yarin Gal", "Philipp Hennig"]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.11181"
summary: Replaces the equal singular values of Muon's update by powers of the gradient's or by pseudo-random numbers, and finds nearly the same validation loss on GPT-2 with 124 million parameters.
review: draft
---

## What it shows

- Muon keeps the singular vectors of its momentum matrix and sets every singular value to one. The paper keeps the singular vectors and changes the values. Freon, with an exponent $c$, raises the singular values to the power $1 - 2c$, so that $c = 0$ is gradient descent, $c = 1/2$ is Muon and $c = 1$ inverts them. Kaon replaces them by the output of a chaotic iteration, at the cost of a Muon step. TruncatedSGD sets the largest ones to zero (Section 2).
- On a GPT-2 model with 124 million parameters, trained on WikiText with 8 to 10 learning rates for each method, Kaon and the exponents from $1/3$ to $3/4$ reach a final validation loss within 0.06 of Muon's. SGD with momentum and its truncated versions stay more than 0.8 above it (Figure 4; the paper prints no table, and the numbers are computed from the curves).
- On a NanoGPT run of about 1,900 steps, Muon, Kaon and the exponents $2/3$ and $3/4$ end within about 0.02 of each other, on average over three seeds (Figures 2 and 3).
- A steepest descent step in a norm that rotations leave unchanged always keeps the order of the gradient's singular values (Theorem 2.1). So Freon with $c > 1/2$, TruncatedSGD and Kaon are steepest descent in no such norm.
- With steps that keep the singular vectors of the full gradient, the smallest gradient so far tends to zero under mild conditions on the new singular values (Theorem 2.3), also when these are random (Theorem 2.5).
- The paper proposes that what matters is how well the batch gradient agrees with the full gradient along the step, and how far the loss can fall along it. It derives limits of both in a random feature model with Gaussian activations of mean zero (Section 3.2). In a simulation of that model with ReLU features, the best step size of the spectral update is nearly constant in time and that of gradient descent oscillates (Section 3.3, Figure 5).

> [!notation]
> - $c$ — the exponent of Freon: each singular value is raised to the power $1 - 2c$.

## Limits

- One kind of model, GPT-2, and one kind of data, text (Appendix C). The GPT-2 sweep reports no seeds and no error bars. The data of the NanoGPT runs are not stated.
- The abstract says that the best exponents lie strictly above $1/2$. In the sweep of the final validation loss the lowest value is the one at $c = 1/2$. The support for larger exponents is the change of the loss after a single step, which the paper finds to fluctuate from batch to batch (Section 3.3).
- The caption of Figure 4 gives the size of WikiText-2 as 118 million tokens. That is close to the size of [[WikiText-103]], and the text does not explain it.
- The convergence theorems are for one weight matrix, the full gradient and no momentum. The paper calls them a sanity check and not a tight rate.
- The paper compares losses. It does not measure margins, or anything else that would say which of several solutions an optimizer selects.
