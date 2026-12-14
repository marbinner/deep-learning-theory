---
type: definition
kind: property
aliases: [Implicit regularization]
summary: The preference of an optimization algorithm for one of the many parameter values that minimize a training objective, which the objective itself does not distinguish.
source: "[[soudry2018implicit]]"
locator: "Section 1"
review: draft
---

An optimization algorithm has an **implicit bias** when, among all parameter values that minimize its training objective, it converges to a particular subset because of the path the algorithm takes, and not because the objective prefers that subset. The objective is underdetermined: several parameter values, often infinitely many, attain the same minimum.

```figure
id: implicit-bias-minimum-norm
title: Of all the parameters that fit the data, gradient descent from zero reaches the one of least norm
about: A schematic in the plane of two parameters of a linear regression with more parameters than samples. The line holds every parameter vector that fits the data, each a minimizer of the training loss. Gradient descent from zero moves perpendicular to the line and stops at its point nearest to zero, the minimum-norm least squares estimator, where the dashed circle of that norm touches the line, as the result "Gradient descent from zero converges to the minimum-norm least squares solution" states.
frame: -1.5 .. 10.5 | -1 .. 6.5
let: r = sqrt(2.2^2 + 4.4^2)
curve: -1.5 .. 4.92 | sqrt(r^2 - x^2) | | grey dashed
line: (-0.5, 5.75) (10.5, 0.25) | every *θ* that fits the data | above
arrow: (0, 0) (2.2, 4.4) | gradient descent from 0 | right
dot: (0, 0) | 0 | grey below
dot: (2.2, 4.4) | *β̂*, the least norm | second left
```

## Remarks

- The term *implicit regularization* is also used, especially when the selected solution has a smaller norm, margin or rank than a typical minimizer.
- An implicit bias is a property of the algorithm and its initialization, not of the objective alone. Two algorithms that reach zero training error can select different solutions.
- The simplest example is least squares with more parameters than samples, where every parameter vector on an affine subspace fits the data: [[Gradient descent from zero converges to the minimum-norm least squares solution]], which the figure draws.
