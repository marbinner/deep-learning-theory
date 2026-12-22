---
type: paper
title: "Outbreak-size distributions under fluctuating rates"
authors: [Jason Hindes, Luis Mier-y-Teran-Romero, Ira B. Schwartz, Michael Assaf]
year: 2023
venue: "arXiv preprint"
arxiv: "2308.13439"
summary: "Computes how the size of an epidemic is distributed when the rates of infection and recovery fluctuate, for slow noise and for weak white noise."
review: draft
---

## What it shows

- **The model.** The standard epidemic model of susceptible, infected and recovered people, with rates of infection and recovery that fluctuate randomly with a finite correlation time.
- **Slow noise.** If the rates hardly change during an outbreak, the distribution of its size follows from the known size at fixed rates.
- **White noise (Section IV).** For fast and weak noise the authors compute the distribution by an expansion for small noise, and the variance of the outbreak size in closed form (equations 16 and 17).

## Limits

- The white-noise formulas are for weak noise at a fixed distance above the epidemic threshold, by an expansion that is not a proof.
- It does not treat learning. This wiki uses it for the comparison in [[After SGD's loss spike the curvature of a two-layer linear network lies below the critical value by a random amount with an explicit law]].
