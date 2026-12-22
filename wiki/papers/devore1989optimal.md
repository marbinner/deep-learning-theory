---
type: paper
title: "Optimal nonlinear approximation"
authors: ["Ronald A. DeVore", "Ralph Howard", "Charles Micchelli"]
year: 1989
venue: "Manuscripta Mathematica 63(4)"
doi: "10.1007/BF01171759"
summary: "Defines how well a set of functions can be approximated from a given number of parameters that depend continuously on the function, and bounds this from below by the size of the largest ball inside the set."
review: draft
---

## What it shows

- **Equation 1.4** defines the continuous nonlinear width of a set of functions: the smallest error with which every function in the set can be recovered from $q$ numbers that depend continuously on it. Nothing is asked of the map that recovers it.
- **Theorem 3.1**: this width is at least the Bernstein width, which is the radius of the largest ball of dimension $q+1$ that the set contains. The proof uses Borsuk's theorem on antipodal points.
- For balls of Sobolev and Besov spaces this gives the same rates as for linear methods in many cases.

## Limits

- The numbers have to be read all at once. If a number may be chosen after the previous ones are known, much fewer are enough.

> [!notation]
> - $q$ — how many numbers describe a function.
