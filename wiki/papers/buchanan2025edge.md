---
type: paper
title: "On the Edge of Memorization in Diffusion Models"
authors: [Sam Buchanan, Druv Pai, Yi Ma, Valentin De Bortoli]
year: 2025
venue: "arXiv preprint"
arxiv: "2508.17689"
summary: "Proposes that a trained denoiser memorizes exactly when the training loss of a partially memorizing denoiser is no larger than that of a generalizing one, and tests the criterion on Gaussian mixtures."
review: draft
---

## What it shows

- The non-parametric minimizer of the denoising objective is a softmax over the training samples and memorizes them (Section 2, Eq. (8)).
- A hypothesis: there is a loss weighting such that a trained denoiser with a given number of parameters memorizes if and only if the training loss of the partially memorizing denoiser with a given number of parameters is no larger than that of the generalizing denoiser (Section 3).
- In a laboratory of equally weighted Gaussian mixtures, with denoisers that are Gaussian mixtures with as many components as the model has parameters, the excess training losses of the generalizing denoiser and of the partially memorizing one are estimated in high dimension, and their crossover is solved for the number of components as a linear function of the number of samples (Section 3, Eqs. (20) and (21)).
- Trained denoisers in the laboratory show a phase transition from generalization to memorization as the number of components grows, and the location of the transition is predicted from the approximate losses to within one or two components on average, with a predicted location of four fifths of the number of samples (Section 4, Figures 2 and 3).
- A low-rank Gaussian mixture whose samples resemble monochromatic images shows the same qualitative transition (Section 4.2, Figure 5).

## Limits

- The hypothesis is not proved. The paper calls it a hypothesis, tests it in its laboratory, and says that it has not been formally explored by prior work.
- The loss estimates are high-dimensional asymptotics with a constant between one and two, and the crossover is an approximation, not a theorem about a trained network.
- The experiments train denoisers from the Gaussian-mixture class, not deep networks; the paper says that extending the laboratory to capture intrinsic dimensionality and partial data replication is future work.
- The memorization criterion is the nearest-neighbour ratio of Yoon et al. with a threshold of $1/3$, and a denoiser counts as memorizing on average when at least half of its samples are memorized (Section 4).
