---
type: paper
title: "Effects of Feature Correlations on Associative Memory Capacity"
authors: [Stefan Bielmeier, Gerald Friedland]
year: 2025
venue: "ICLR 2025 New Frontiers in Associative Memories Workshop (arXiv:2508.01395)"
arxiv: "2508.01395"
summary: Empirically measures how feature correlation and Hamming separation affect the capacity of a dense associative memory on synthetic skewed and binarized MNIST patterns.
review: draft
---

## What it shows

- Constructs synthetic skewed Rademacher pattern subsets and binarized MNIST subsets with controlled average Hamming separation, and measures the capacity of a dense associative memory with a rectified polynomial interaction by binary search.
- Finds empirically that memory capacity scales exponentially with average pattern separation, both for synthetic patterns and for binarized MNIST.
- Finds that at a fixed separation, synthetic patterns achieve consistently higher capacity than binarized MNIST patterns, with the gap slightly larger at higher polynomial degree, and that capacity grows exponentially with the polynomial degree for both datasets.
- Reports that as the polynomial degree increases, the capacity drop of correlated MNIST data relative to synthetic data becomes more pronounced, while higher separation partially mitigates it.

## Limits

- The measurements use one dense associative memory architecture with polynomial degrees from 6 to 38, one retrieval check with zero allowed error after one asynchronous update, and fixed input dimension 784.
- Capacity values above 49 are excluded because each constructed subset contains only 50 patterns, so the measurements saturate and do not resolve larger capacities.
- The study is empirical on synthetic and MNIST subsets; it does not prove a capacity law for general correlated feature distributions or for other associative-memory architectures.
