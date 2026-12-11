---
type: result
summary: "Solving the bilinear law for the dense size with the same loss gives an effective parameter count in which routed and dense models scale alike, and which implies that routing stops paying above a cutoff size at a fixed token count."
rigor: empirical
provenance: published
source: "[[clark2022unified]]"
locator: "Section 5.1, Eqs. (11) and (12); Section 5.2, Eq. (13)"
assumes: ["[[Mixture of experts layer]]", "[[A multi-trillion-token English text corpus]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[A fixed training duration across model sizes]]", "[[AdamW]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Saturation of the benefit of routing]]"]
quantity: ["[[Effective parameter count]]"]
about: ["[[Scaling laws for mixture of experts]]"]
unreported: [initialization]
review: draft
---

Let $R(p)$ be the loss predicted by [[The loss of a routed language model is bilinear in the logarithm of its size and of its expert count|the bilinear law]] for a dense model of $p$ parameters. The [[Effective parameter count|effective parameter count]] of a routed model with $p_{\mathrm{act}}$ active parameters and $E$ experts is the $p$ that solves $R(p) = R(p_{\mathrm{act}}, E)$, and substituting it into the law turns the law into a power law in that one variable,

$$\log_{10} R = a_1 \log_{10}\bar p + a_4,$$

with the exponent $a_1$ of a dense model. Routed and dense models therefore lie on one line when the loss is plotted against $\bar p$, over the four orders of magnitude that the models span.

The effective parameter count also says where routing stops paying. It exceeds the dense size only while the dense size is below a cutoff,

$$p_{\mathrm{cutoff}} = 10^{-a_2/a_3},$$

and above it the effective parameter count of a routed model is at most its dense size, so routing does not improve on a dense model of the same size. With the fitted coefficients this cutoff is 937 billion parameters for Sinkhorn-BASE routing, 85 billion for routing trained by reinforcement learning and 83 billion for hash routing. The source says that these values depend on the number of tokens seen and are expected to rise with it.

> [!notation]
> - $p_{\mathrm{cutoff}}$ — the dense size above which the effective parameter count of a routed model is at most its dense size.

```quote
We leverage Eq. (1) to compute the size $\bar{N}$ of a dense model giving the same performance as a Routing Network. Specifically, we solve for $L(\bar{N},1)=L(N,E)$, yielding

$$\bar{N}\triangleq{\left(N\right)}^{\alpha(\hat{E})/\alpha(E_{\start})}{\left(\hat{E}/E_{\start}\right)}^{b/\alpha(E_{\start})}$$

(11)

Here $\alpha(E)=a+c\log E$. Given a model with $N$ and $E$, we call $\bar{N}$ that model’s Effective Parameter Count (or epc). Eq. (1) predicts that the performance of all models increases as a power law in this variable

$$\log L(N,E)=a\log\bar{N}(N,E)+d.$$
```

## Method

The result is a rewriting of the fitted law of the previous result, and it inherits its runs: 168 models of three routing techniques, six dense sizes from 15 million to 1.3 billion parameters, expert counts from 2 to 512, and 130 billion tokens for every model. The closed form of the effective parameter count is the source's Eq. (11), and the cutoff follows from setting it equal to the dense size: the source writes the cutoff as `10^{-b/c}` in its Eq. (13), while the sentence that reports the three values writes `\log N_{cutoff}=b/c`; the values it reports, 937, 85 and 83 billion, are those of the form of Eq. (13).

## Remarks

- The cutoff is a property of the fitted law at one token count. The source says that it is highly dependent on the number of tokens seen, and that it is expected to increase with more tokens; the result is not a claim about training with more tokens.
- The source reports that a decrease of $0.01$ in the exponent $a_2$ would move the predicted cutoff of routing trained by reinforcement learning from 85 billion to 9 billion, and it reports a run at 7 billion parameters where that routing still improves on the dense model; it reads this as a bound on its error rather than a refutation of the fit (Appendix G).
- The effective parameter count is a property of the fit and not of the network: it is the inverse image of the loss under the law, so it inherits every error of the law.
