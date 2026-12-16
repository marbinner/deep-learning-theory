---
type: definition
kind: object
axis: [data, target]
summary: A next-token task in which a context pairs objects with labelled boxes and the model must name the object in the queried box.
source: "[[dai2024representational]]"
locator: "Section 4.2, Dataset"
review: draft
---

An **entity tracking task** is a next-token prediction task in which a context consists of sentences pairing objects, called attributes, with labelled containers such as boxes, called entities, and the model is asked to name the object contained in a queried box. In the dataset the source uses, each sample has 7 entity-attribute pairs, and templates for different relations generate five further datasets.

```quote
Dataset To explore the internal representation that enables binding, we adopt the entity tracking dataset Kim and Schuster (2023); Prakash et al. (2024). The dataset consists of English sentence describing a set of objects (here called attributes) located in a set of boxes with difference labels (here called entities), and the task is to infer what is contained by a given box. For instance, when a LM is presented with “The coffee is in Box Z, the stone is in Box M, the map is in Box H, … Box Z contains the”, the LM should infer the next token as “coffee”. Each sample involves $7$ EA pairs. To evaluate the binding in various context, we also apply the templates shown in Table 2 to generate other $5$ datasets with different relation
```

## Remarks

The source draws entities and attributes from a fixed pool of one-token names and objects (523 names and 224 objects), and it samples $n=1000$ contexts from each relation dataset for analysis; $n$ here counts evaluation contexts, not training examples, so the note uses no symbol for it. The paper analyzes the query activations rather than the context activations (Limitations).
