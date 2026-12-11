---
type: paper
title: "No-Free-Lunch theorems in the continuum"
authors: ["Aureli Alabert", "Alessandro Berti", "Ricard Caballero", "Marco Ferrante"]
year: 2015
venue: "Theoretical Computer Science, vol. 600, pp. 98--106"
arxiv: "1409.2175"
doi: 10.1016/j.tcs.2015.07.029
summary: "Reformulates the No Free Lunch property of a distribution over objective functions as a property of a stochastic process, and shows that on a continuum domain only trivial processes have it: second-order NFL processes are constant."
review: draft
---

## What it shows

- Restates the Wolpert–Macready theorem in the language of probability: for finite search and cost spaces and the uniform distribution over all functions, the law of the sequence of observed cost values is the same for every algorithm (Theorem 2.1).
- Defines the No Free Lunch property of a stochastic process with respect to a performance measure, and the NFL property itself when it holds for every performance measure (Definitions 3.1 and 3.2).
- Shows that the NFL property can hold in the continuum for non-trivial-looking processes: processes with independent and identically distributed variables, and constant processes (Examples 3.4).
- Proves that a measurable process with mutually independent variables is constant with probability one at almost every point (Theorem 3.5), and that a measurable, second-order, centered, unit-variance process with the NFL property is constant (Theorem 3.9, with Corollary 3.10 removing the centering and scaling).
- Concludes that in the continuum the conditions for a No Free Lunch theorem are far too restrictive to be found in practice, so every practical situation carries information that permits, in principle, choosing algorithms better than blind search (Section 4).

## Limits

- The theorems concern processes on the interval $[0,1]$ with real values; the search algorithms are allowed to sample any points of the continuum, and the performance measures are functions of the observed values.
- The paper states that the argument of Auger and Teytaud's Theorem 4.1, which it improves on, has a gap, and that its own Theorem 3.9 keeps a technical hypothesis of second-order moments that it could not remove (Introduction).
- It is a mathematics paper about the existence of NFL theorems, not about any learning algorithm's performance on data.
