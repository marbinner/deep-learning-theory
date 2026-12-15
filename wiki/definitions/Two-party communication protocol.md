---
type: definition
kind: procedure
summary: A rule by which Alice and Bob exchange bits, each message depending only on the sender's input and the history of messages, until they compute a function of their joint inputs.
source: "[[roughgarden2015communication]]"
locator: "Section 4.2.1"
review: draft
---

A **two-party communication protocol** is a rule by which two players, Alice and Bob, who hold inputs $u \in \mathcal{U}$ and $v \in \mathcal{Z}$ respectively, exchange bits to compute a function $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$. The protocol specifies, as a function of the messages sent so far, whose turn it is to speak, when the communication ends, and the value computed at each end state. A message a player sends may depend only on that player's own input and on the history of messages sent so far.

```quote
A deterministic communication protocol specifies, as function of the messages sent so far, whose turn it is to speak. A protocol always specifies when the communication has ended and, in each end state, the value of the computed bit. [...] The only constraint faced by the players is that what a player says can depend only on what the player knows — his or her own input, and the history of all messages sent so far.
```

> [!notation]
> - $\mathcal{U}$, $\mathcal{Z}$ — the finite sets of inputs held by Alice and Bob.
> - $u$, $v$ — the inputs held by Alice and Bob.
> - $g$ — the function $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ that the two players compute.

## Remarks

- The source calls it a *deterministic* protocol; a protocol with randomness is defined in [[Randomized communication complexity]].
- The source also presents the equivalent picture of a protocol as a binary tree, whose internal nodes name the speaker and whose leaves carry the output ([[roughgarden2015communication]], Section 4.2.3).
- The protocol computes $g$ when every input pair $(u,v)$ ends at a leaf whose value is $g(u,v)$.
