---
type: paper
title: "Formal Language Recognition by Hard Attention Transformers: Perspectives from Circuit Complexity"
authors: [Yiding Hao, Dana Angluin, Robert Frank]
year: 2022
venue: "Transactions of the Association for Computational Linguistics"
arxiv: "2204.06618"
doi: 10.1162/tacl_a_00490
summary: Shows that unique and generalized unique hard-attention transformers recognize only languages in AC0, and that averaging hard attention recognizes languages outside it.
review: draft
---

## What it shows

- Generalized unique hard attention transformers (GUHAT), a model with no restriction on the activation values or the functions the network computes, recognize only languages in `\mathsf{AC}^{0}`: every language in GUHAT is recognized by a family of constant-depth polynomial-size Boolean circuits (Theorem 1).
- Unique hard attention transformers (UHAT), the restricted model with rational activation values, bilinear attention, ReLU feedforward networks and masked attention, are a subclass of GUHAT, so the same upper bound holds for them; the paper also shows that every UHAT is simulated by an averaging hard attention transformer (AHAT), so UHAT is a strict subclass of AHAT (Proposition 1).
- The upper bound subsumes the earlier limitation of [[hahn2020theoretical]] to PARITY and the DYCK languages, and it also puts MAJORITY and EQUALITY outside GUHAT: Furst et al. showed that PARITY, MAJORITY and EQUALITY are outside `\mathsf{AC}^{0}` (Section 7), so GUHAT does not contain them (Corollary 2), and the same holds for the DYCK languages for every number of bracket types (Corollary 3).
- Averaging hard attention is not confined to `\mathsf{AC}^{0}`: MAJORITY is recognized by an AHAT (the paper cites Pérez et al. 2019), and DYCK-1 is recognized by an AHAT (the paper cites Bhattamishra et al. 2020), so AHAT contains languages that GUHAT and UHAT cannot.
- The proof puts every GUHAT in an informative normal form that preserves all earlier activation values, bounds the number of bits needed to represent an activation value at each layer by a quantity that grows with the layer index and the number of heads but only logarithmically with the input length (Lemma 2), and builds a constant-depth circuit that compares attention scores and selects the attended value (Section 7).

## Limits

- The result is about the encoder portion of the transformer, viewed as a string acceptor over a finite alphabet with an end-of-sequence symbol; it says nothing about decoder-only models, generation, or what training finds.
- GUHAT and UHAT use hard attention, in which each head attends to exactly one position. The paper leaves soft attention open, and its Section 8 asks whether soft attention is strictly more powerful than even averaging hard attention.
- The upper bound is on the languages recognized, not on the parameters: it holds for every choice of the weights and every depth and number of heads of a GUHAT.
- The paper does not give a lower bound matching `\mathsf{AC}^{0}`; it places GUHAT inside the class, and shows that AHAT leaves it, without characterizing either exactly.
