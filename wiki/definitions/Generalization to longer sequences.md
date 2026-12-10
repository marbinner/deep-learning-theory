---
type: definition
kind: property
summary: A model generalizes to longer sequences when it is trained on sequences up to some length and still performs the task on sequences longer than any it saw.
about: "[[Computational power of recurrent networks]]"
review: draft
---

A model **generalizes to longer sequences** when it is trained on sequences whose length does not exceed a training range and, without further training, performs the task on sequences longer than that range. The property is about the length of the input, not about a new distribution of symbols: the longer sequences are drawn from the same task.

## Remarks

The property is what the experiments of [[deletang2023neural]] and [[weiss2018practical]] measure: train on a maximum length and test on longer strings. It is a property of a trained model, not of an architecture, and a negative result about it says that the training protocol did not find a solution that extrapolates, not that no parameters of the architecture would.
