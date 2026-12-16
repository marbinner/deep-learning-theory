---
type: paper
title: "From Data Statistics to Feature Geometry: How Correlations Shape Superposition"
authors: [Lucas Prieto, Edward Stevinson, Melih Barsbey, Tolga Birdal, Pedro A. M. Mediano]
year: 2026
arxiv: "2603.09972"
summary: Introduces bag-of-words superposition and shows that correlated features in a ReLU autoencoder can use constructive interference, producing principal-component geometry, semantic clusters and cycles.
review: draft
---

## What it shows

- Defines linear and non-linear superposition by whether a feature is recoverable to tolerance by a linear decoder, and introduces Bag-of-Words Superposition (BOWS), which trains a tied-weight autoencoder on binary bag-of-words vectors of WikiText-103 (Section 2).
- Shows that for a linear autoencoder the optimal reconstruction is the orthogonal projection onto the top $m$ principal components of the feature covariance; when the covariance has rank at most $m$, its interference is proportional to the signal, so correlated features support one another rather than only interfering (Section 3.1).
- Argues heuristically that weight decay and a tight bottleneck favor this low-rank, constructive solution because its squared weight norm is $m$ rather than scaling with the number of features (Section 3.1).
- Trains linear and ReLU autoencoders on synthetic correlated data with cyclic covariance: the ReLU autoencoder follows the circular principal-component geometry for tight bottlenecks and moves to antipodal pairs, filtered by the ReLU, at larger widths (Section 3.2).
- Trains ReLU autoencoders on WikiText: semantic clusters appear at small width and under weight decay; the months of the year form a circle inherited from their covariance and pass a linear-decoder test; constructive interference and ReLU filtering coexist; and frequent words are more often found in linear superposition than rarer ones (Section 4).

## Limits

The experiments are on tied-weight autoencoders, a synthetic cyclic dataset and WikiText-103 with OpenWebText replications; the paper states that it does not give a complete mathematical characterization of when constructive interference or ReLU-based filtering dominates (Section 7). Its analysis uses the second-moment matrix of the data and does not test whether two feature distributions with the same frequencies and covariance but different higher-order co-activation patterns give different learned geometries.
