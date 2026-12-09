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

## Remarks

- The term *implicit regularization* is also used, especially when the selected solution has a smaller norm, margin or rank than a typical minimizer.
- An implicit bias is a property of the algorithm and its initialization, not of the objective alone. Two algorithms that reach zero training error can select different solutions.
