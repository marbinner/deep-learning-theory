---
type: result
summary: An Elman network with rational weights and infinite-precision states can simulate a Turing machine, which makes recurrent networks Turing complete.
rigor: proved
kind: theorem
provenance: published
source: "[[weiss2018practical]]"
locator: "Section 1"
assumes: ["[[Infinite-precision state]]", "[[Unbounded computation time]]"]
independent-of: ["data", "target", "initialization", "objective", "algorithm"]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

A single-layer Elman network with a sigmoid activation, rational weights and infinite-precision states can simulate a Turing machine, so recurrent networks of this kind are Turing complete. The construction reads the whole input into the state and then performs the machine's computation, so it uses unbounded time after the input has been consumed. The network has [[Turing-machine simulation]] of the machine.

```quote
with a sigmoid activation function, rational weights and infinite precision states can simulate a Turing-machine in real-time, making RNNs Turing-complete.
```

## Proof

The source states the result in its introduction (Section 1) and attributes it to Siegelmann and Sontag (1992, 1994) and Siegelmann (1999); it does not reproduce the construction. It uses the result as the classical baseline against which it measures input-bound finite-precision RNNs.

## Remarks

The result needs rational weights and infinite precision, and the source's next sentence says the construction reads the entire input into the state first and only then performs the computation, using unbounded time (Section 1). It says that some setting of the parameters simulates the machine; it does not say that training finds that setting, and it does not apply to a finite-precision network.
