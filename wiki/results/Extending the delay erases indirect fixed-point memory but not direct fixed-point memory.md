---
type: result
summary: Beyond the trained delay, direct fixed-point networks keep their memory activity, while indirect fixed-point networks let the representation decay and eventually forget it.
rigor: empirical
provenance: published
source: "[[ghazizadeh2021slow]]"
locator: "Section 0.4, Figure 5a and 5b"
assumes: ["[[Recurrent network (definition)]]", "[[Sequential pattern matching task]]", "[[Temporally restricted FORCE training]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

On the trained networks of [[ghazizadeh2021slow]], extending the delay beyond the nominal training duration separates the two fixed-point mechanisms. Direct fixed-point networks keep the delay activity unchanged at their fixed points even at five times the nominal delay and still produce the correct response after the extended delay. Indirect fixed-point networks lose the representation as the activity drifts away during the extended delay, and their deviation from the correct post-delay pattern grows once the delay is extended beyond roughly the nominal duration ([[ghazizadeh2021slow]], Section 0.4, Figure 5).

```quote
For DFP encoding, regardless of the length of the extended delay, the neural activity is unaffected since the network uses fixed points as the invariant structure to encode memory traces. Consequently, after the extended delay ends and the network receives the second stimulus, task computations can be executed correctly.
[...]
However, for IFP encoding, during the extended delay interval, neural activity gradually drops away which results in loss of function due to deviation from the ‘correct’ activity pattern upon receiving the second stimulus.
[...]
As expected, for DFP encoding this deviation is near zero. In contrast, for IFP the networks can tolerate extended delay up to % 100 of the nominal delay, after which point performance gradually drops, i.e., the correct representation is ‘forgotten’.
```

## Method

The source extends the delay period to five times the nominal delay, compares the neural activity of direct and indirect fixed-point networks, and plots the deviation from the nominally correct post-delay activity as a function of delay extension over all trained networks of the four mechanism types ([[ghazizadeh2021slow]], Section 0.4, Figure 5). For direct fixed-point networks the deviation stays near zero; for indirect fixed-point networks it grows after the extended delay passes about the nominal length.

## Remarks

- The result concerns the networks and the sequential pattern-matching task of the source, and the nominal delay it trains on.
- The loss of function in the indirect mechanism is the same slow drift that lets it maintain a memory for the trained delay; the source calls this behavior forgetting and reports it for indirect fixed-point, limit-cycle and mixed networks.
