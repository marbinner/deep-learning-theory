---
type: result
summary: The distribution that the logit lens gives at an intermediate layer is systematically biased away from the model's final distribution, by around 4 to 5 bits over most layers of GPT-Neo-2.7B with the last transformer layer kept in the probe.
rigor: empirical
provenance: published
source: "[[belrose2023tuned]]"
locator: "Section 2, Eqs. (5)–(6) and Figure 3"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Held-out natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Logit lens and tuned lens]]"]
review: draft
---

The lens at layer $\ell$ is called unbiased if, for every token of the vocabulary, the probability it assigns to that token, averaged over the token positions of a sequence and over the sequences of the data, equals the probability that the final layer assigns to it. The source measures the departure from this by the Kullback–Leibler divergence between the two marginal distributions. On GPT-Neo-2.7B, with the last transformer layer kept in the probe as the source does for that model, the logit lens is biased by around 4 to 5 bits over most layers, a bias that the source finds large: for comparison, it reports 0.0068 bits for the divergence between the final-layer distribution of Pythia 160M and that of Pythia 12B.

```quote
In practice, Equation 6 will never hold exactly. We measure the degree of bias using the KL divergence between the marginal distributions, $D_{KL}(p\>||\>q_{\ell})$. In Figure 3 we evaluate the bias for each layer of GPT-Neo-2.7B. We find the bias of the logit lens can be quite large: around 4 to 5 bits for most layers. As a point of comparison, the bias of Pythia 160M's final layer distribution relative to that of its larger cousin, Pythia 12B, is just 0.0068 bits.
```

## Method

For each sequence of held-out text and each token position in it, the source records the distribution that the lens gives at each layer and the distribution that the final layer gives, averages each over the positions of a sequence, and then averages over the sequences of the evaluation sample. The bias is the Kullback–Leibler divergence between the two averaged distributions, a number in bits that is zero exactly when the lens assigns every token the final layer's average probability. The same measurement is made for the tuned lens, whose bias is reported to be lower. For GPT-Neo the last transformer layer is kept in the probe, so that the lens there includes that layer's residual update; for GPT-2, GPT-NeoX-20B, OPT and Pythia the source leaves it out.

## Remarks

- The average over positions makes the bias a property of the dataset as well as of the model, so the number is not a statement about any one sequence.
- A biased lens cannot be read as a belief that updates with the evidence of the later layers, the argument the source makes: a reader who knows the direction of the bias can bet against the lens at an earlier layer in expectation.
- The measurement says nothing about the order of the tokens at one position, only about the average mass that the lens gives to each token.
