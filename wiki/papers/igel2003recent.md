---
type: paper
title: "Recent Results on No-Free-Lunch Theorems for Optimization"
authors: ["Christian Igel", "Marc Toussaint"]
year: 2003
venue: "arXiv preprint arXiv:cs/0303032"
arxiv: "cs/0303032"
summary: "Shows that the mean performance of all algorithms is equal over a subset of functions exactly when the subset is closed under permutation, and for non-uniform distributions exactly when the distribution is constant on each histogram class."
review: draft
---

## What it shows

- States the NFL-theorem of Wolpert and Macready for a finite search space and a uniform distribution over all objective functions, and the sharpened version: the mean performance of all algorithms is equal over a subset of the functions if and only if the subset is closed under permutation and each function in it is equally likely (Theorems 2.1 and 2.2).
- Characterizes the subsets closed under permutation as unions of histogram classes, the equivalence classes of functions with the same histogram (Lemma 1).
- Computes the expected number of evaluations needed to find a desirable solution, averaged over the functions with a given number of desirable points (Theorem 3.1).
- Counts the subsets closed under permutation and shows that their fraction among all subsets decreases with the sizes of the search and cost spaces, converging to zero double exponentially fast in the size of the search space when the cost space is large enough (Theorem 4.1).
- Shows that a subset in which every function's steepness, respectively every function's number of local minima with respect to a neighborhood relation, stays below the maximum attainable on that subset is not closed under permutation (Theorem 5.1 and Corollaries 1 and 2).
- Gives a necessary and sufficient condition for NFL results under an arbitrary non-uniform distribution: the distribution must be constant on each histogram class, a condition of measure zero among distributions (Theorem 6.1).

## Limits

- The theorems are about black-box search on a finite search space with a finite set of cost values, and about the distribution over objective functions; they say nothing about the performance of any particular algorithm on real problems.
- Some of the results it summarizes are proved in papers the source does not reproduce (references [4] and [5] of the source).
