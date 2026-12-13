---
type: definition
kind: object
family: connection
aliases: [Residual block, Skip connection, Shortcut connection]
summary: A stack of layers whose output is added to its own input, so that the stack learns the difference between what it is given and what it should produce.
axis: architecture
source: "[[he2016deep]]"
locator: "Section 3.1, Eq. (1)"
review: draft
---

A **residual connection** is a stack of layers with an extra path that carries its input straight to its output, where the two are added. A stack of layers that would compute a mapping $\mu$ is instead asked to compute the difference between that mapping and what it was given, and the block computes the sum of the two. With $x$ the input to the stack and $y$ its output,

$$y = F(x; \theta) + x ,$$

where $F(x;\theta)$ is the **residual function**: the part the stack of layers computes, with $\theta$ its weights, and $x$ the part the connection carries through untouched. The nonlinearity of the block comes after the addition, so the sum passes through an activation before it reaches the next stack.

The two operands of the sum have to have the same shape. Where the input and the output of a block differ in width, the carried part is first passed through a linear projection $P$ of its own,

$$y = F(x; \theta) + P x ,$$

and elsewhere the projection is the identity: the connection adds no parameter and no computation, so a residual network and the plain network it is built from have the same depth, the same width and the same number of parameters ([[he2016deep]], Section 3.2).

```quote
Formally, in this paper we consider a building block defined as: [...] Here $\mathbf{x}$ and $\mathbf{y}$ are the input and output vectors of the layers considered. The function $\mathcal{F}(\mathbf{x},\{W_{i}\})$ represents the residual mapping to be learned. [...] The operation $\mathcal{F}+\mathbf{x}$ is performed by a shortcut connection and element-wise addition. We adopt the second nonlinearity after the addition (i.e., $\sigma(\mathbf{y})$, see Fig. 2).
```

> [!notation]
> - $\mu$ — the mapping that a stack of layers is meant to compute.
> - $F$ — the residual function: the mapping the stack of layers of a block computes, added to the input of the block.
> - $P$ — the linear projection that a shortcut applies to its input where the input and the output of the block do not have the same width.

## Remarks

- The source writes the mapping to be fit as `$\mathcal{H}(\mathbf{x})$`, the residual as `$\mathcal{F}(\mathbf{x},\{W_{i}\})$`, the projection as `$W_{s}$` and the activation as `$\sigma$`; here they are $\mu$, $F$, $P$ and $\varphi$, the last because $\sigma$ is a standard deviation in this wiki. The symbol `$\mathcal{F}$` is the function class elsewhere in the wiki, so the residual function of a block is $F$ here.
- The residual function is a stack of two or three layers in the networks of [[he2016deep]]; a stack of one layer makes the block $y = W^{(1)} x + x$, which the source reports as showing no advantage over a plain linear layer (Section 3.2).
- The identity shortcut is what makes the comparison fair. Where the shortcut is a projection with parameters, the residual network has more parameters than its plain counterpart, and the two no longer differ in the connection alone (Section 3.2, Table 3 of the source).
- [[srivastava2015highway]] replace the fixed addition by a learned gate that trades the transformed input against the input itself, so that a layer of a highway network sits between a plain layer and a pass-through, which its source says it never reaches exactly. The identity shortcut of this definition is never closed: all the information is always passed through, with the residual function learned on top of it ([[he2016deep]], Section 2).
- A residual block is one step of an explicit Euler discretization of a flow, which is what [[Neural ODEs|Neural ordinary differential equations]] take as their limit; this page says nothing about that limit.