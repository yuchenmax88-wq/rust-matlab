"""Exact independent math from caller-supplied binary64 raw actual accepted states."""
import struct
from fractions import Fraction as F
REL=64*F(1,2**52)
def read64(hex_or_int):
    bits=int(hex_or_int,16) if isinstance(hex_or_int,str) else hex_or_int
    return F.from_float(struct.unpack('>d',bits.to_bytes(8,'big'))[0])
def be(previous_v_bits,current_v_bits,current_z_bits,drive_bits):
    p,v,z,I=map(read64,[previous_v_bits,current_v_bits,current_z_bits,drive_bits])
    rk=v+z-I;delta=v-p;rs=z-delta;ideal=(I+p)/2
    assert v-ideal==(rk-rs)/2
    work=I*v;R=v*v;C=v*z;E=(v*v-p*p)/2;D=delta*delta/2
    assert C-E-D==v*rs and work-R-C==-v*rk and work-R-E-D==v*(rs-rk)
    return {'reference_v':ideal,'reference_i':I-ideal,'actual_v':v,'actual_i':z,
            'kcl_defect':rk,'storage_defect':rs,'kcl_scale':abs(v)+abs(z)+abs(I),
            'storage_scale':abs(z)+abs(delta),'ideal_state_error':v-ideal,
            'source_work':work,'resistor_work':R,'branch_work':C,'storage_change':E,'damping':D,
            'stored_energy':v*v/2,'local_energy_defect':C-E-D,'global_energy_defect':work-R-E-D}
def fixed_bdf2(older_v_bits,previous_v_bits,current_v_bits,current_z_bits,drive_bits):
    o,p,v,z,I=map(read64,[older_v_bits,previous_v_bits,current_v_bits,current_z_bits,drive_bits])
    law=(3*(v-p)-(p-o))/2;rk=v+z-I;rs=z-law;ideal=(2*I+4*p-o)/5
    assert v-ideal==2*(rk-rs)/5
    E=(v*v-p*p)/2;C=v*z;G=lambda a,b:(a*a+(2*a-b)**2)/4
    Dg=(v-2*p+o)**2/4
    assert C-(G(v,p)-G(p,o))-Dg==v*rs
    return {'reference_v':ideal,'reference_i':I-ideal,'actual_v':v,'actual_i':z,'kcl_defect':rk,'storage_defect':rs,'law':law,'storage_change':E,'signed_defect':v*law-E,'g_change':G(v,p)-G(p,o),'g_dissipation':Dg,'actual_g_identity_defect':C-(G(v,p)-G(p,o))-Dg}
if __name__=='__main__':
    b=be('3feffffffffffffc','3feffffffffffffe','3cb0000000000000','3ff0000000000000')
    assert b['kcl_defect']==b['storage_defect']==b['global_energy_defect']==0
    assert b['reference_v']==b['actual_v'] and b['reference_i']==b['actual_i']
    print("independent BE actual t8 Fraction witness verified")
