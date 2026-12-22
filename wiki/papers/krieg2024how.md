---
type: paper
title: "How many continuous measurements are needed to learn a vector?"
authors: ["David Krieg", "Erich Novak", "Mario Ullrich"]
year: 2024
venue: "arXiv preprint"
arxiv: "2412.06468"
summary: "Vectors can be recovered to any accuracy from about the logarithm of their length many continuous measurements, if each measurement may depend on the results of the previous ones."
review: draft
---

## What it shows

- Every vector of length $n$ can be recovered up to any given error from $\lceil\log_2n\rceil+1$ real numbers, each of which is a continuous function of the vector that is chosen after the previous numbers are known.
- If all functions are fixed in advance, the theorem of Borsuk and Ulam shows that $n$ numbers are needed.

## Limits

- The measurements are continuous and not smooth or linear, and the paper asks only how many there are.
