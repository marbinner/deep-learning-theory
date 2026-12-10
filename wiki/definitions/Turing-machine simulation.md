---
type: definition
kind: property
summary: A model can simulate a Turing machine when its computation follows the step-by-step evolution of an arbitrary Turing machine and produces the machine's output.
about: "[[Computational power of recurrent networks]]"
review: draft
---

A model has **Turing-machine simulation** when, for an arbitrary Turing machine, there is a setting of its parameters such that the network's computation follows the machine step by step and produces the machine's output. The property is about what some parameters compute, not about what training finds.

## Remarks

[[weiss2018practical]] states the classical result in this form: an Elman network with a sigmoid activation, rational weights and infinite-precision states can simulate a Turing machine, making recurrent networks Turing-complete (Section 1). It attributes the result to Siegelmann and Sontag. The theorem is stated for a network that reads the whole input into its state and then computes, so the simulation uses unbounded time after the input. A model that only simulates a bounded number of steps, or only a finite automaton, does not have this property.
