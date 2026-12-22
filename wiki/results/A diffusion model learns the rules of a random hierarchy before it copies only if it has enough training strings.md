---
type: result
summary: On strings of a random hierarchy model, a large discrete diffusion model learns all rules before it copies if n is large enough. With fewer strings it learns the rules of the lower levels only and satisfies the others by copying.
rigor: empirical
provenance: published
source: "[[favero2025bigger]]"
locator: "Sections 5.3 and 5.4, Figures 4 and 5; Appendix B.3"
assumes: ["[[Random hierarchy model (definition)]]", "[[U-Net]]", "[[Variational loss of a discrete diffusion model]]", "[[Maximal update parametrization of a convolutional network]]", "[[Adam]]", "[[The dataset is far smaller than the model]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Diffusion models]]", "[[Convolutional networks]]"]
shows: ["[[Generalization of a generative model]]", "[[Memorization of the training set]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Train a convolutional [[U-Net]] as a discrete diffusion model on $n$ distinct strings drawn from a [[Random hierarchy model (definition)|random hierarchy model]] with vocabulary size $v = 16$ and branching factor $s = 2$. A generated string is valid if it obeys all the rules, and it is a copy if it is one of the training strings.

- **Enough strings.** With depth $D = 3$ and $q = 4$ synonyms, all rules can be learned from about 4,096 strings. For $n = 4{,}096$ and $n = 16{,}384$ the share of invalid strings falls below 15% before copying starts, so the network generates valid strings that are new. For $n = 256$ it falls only when copying starts. The copying time is proportional to $n$.
- **Too few strings.** With depth $D = 5$ and $q = 3$, all rules need about 10,000 strings. A network trained on $n = 1{,}024$ learns the rules of the three lowest levels one after the other before it copies. The share of its strings that break the rules of the two highest levels becomes small only when copying starts.

```quote
We observe that for $P<4{,}096$, the fraction of errors decreases only in correspondence with memorization: the generated data are valid according to the grammar rules, but they are copies of the training set. For $P>4{,}096$, instead, the fraction of errors decreases before the onset of memorization: the diffusion model is generating valid data that do not belong to the training set, and it is therefore generalizing. [...] This behavior implies that the model never learns the rules at the deeper levels $\ell=4$, $5$ since the number of training data is smaller than the sample complexity, and generates data with global consistency only when it starts memorizing.
```

## Method

The network has 8,192 channels in each layer and 0.4 to 0.7 billion parameters. Its filters have the size and the stride of one group of $s$ symbols, so they match the tree. Tokens are replaced at random by other tokens in the forward process. The network is trained with [[Adam]] at a learning rate of 0.1 and a batch of 32. At each checkpoint the source generates 1,024 strings, compares them with the training set and checks them against the rules.

## Remarks

- **What is learned.** The initialization is one at which a wide network learns features. The training set is fixed and used again and again. The times are numbers of training steps.
- The strings have no label here. The symbol at the root is not shown to the network.
- The numbers of strings that suffice, about 4,096 and 10,000, come from a law in an earlier paper of the authors, by which $v q^{D+1}$ strings are needed. By the same law the rules of a level are learned after a number of steps proportional to the number of strings that they need (Section 5.2). This experiment agrees with it and does not derive it.
- Two networks trained on disjoint sets, in the second setting, keep a stable distance between their outputs until copying starts, and the distance jumps then (Section 5.4, Figure 5). This is the finding of [[Two image denoisers trained on disjoint faces generate nearly the same images until they start copying]] in a setting where the rules are known.
- With Adam and with SGD, each at its largest stable learning rate, copying starts after nearly the same number of steps, in a run at one training set size and with other parameters of the hierarchy (Appendix F, Figure 14).
- Stopped before it copies, the network trained on $n = 16{,}384$ strings uses all rules about equally often and nearly independently of one another, as the data do (Appendix F, Figure 13).
