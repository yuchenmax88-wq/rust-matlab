"""Independent offline reference; no RUAT imports, file reads, data fitting or numerical solver.
Four oriented voltage-feedback circuits. Decimal.exp is the exact interval solution up to
70-digit rounding. The second trace is the scalar BE recurrence, not an ODE tolerance."""
from decimal import Decimal as D, localcontext

def reference(case, subdivisions):
    if case not in ('basic', 'shunt', 'opposed', 'reversed') or subdivisions not in (8,32,128):
        raise ValueError("unknown fixture")
    with localcontext() as ctx:
        ctx.prec = 70
        T, R, C = D(1)/16, D(256), D(1)/1024
        shunt = D(1)/512 if case == 'shunt' else D(0)
        sCap = -1 if case in ('opposed','reversed') else 1
        sDrive = -1 if case == 'reversed' else 1
        gain = D('1.5') * (-1 if case == 'opposed' else 1)
        k = (1/R + shunt)/C
        h = T/subdivisions
        a = (-h*k).exp()
        b = 1/(1+h*k)
        def generate(decay):
            x = D('-0.25') # oriented capacitor voltage, not ground-referenced.
            u = D(0)
            for j in range(8*subdivisions+1):
                if j:
                    eq = D(sCap*sDrive)*u/(R*(1/R+shunt))
                    x = eq+(x-eq)*decay
                if j%subdivisions==0:
                    u = gain*(D('1.25')-x)
                i = D(sCap*sDrive)*u/R-(1/R+shunt)*x
                yield (j*h, int(j%subdivisions==0), x, u, u, i)
        return list(zip(generate(a), generate(b)))
