/// Sample HL7 messages for testing, ported from Python tests/samples.py.

/// Standard ORU^R01 message
pub const SAMPLE_HL7: &str = "\
MSH|^~\\&|GHH LAB|ELAB-3|GHH OE|BLDG4|200202150930||ORU^R01|CNTRL-3456|P|2.4\r\
PID|||555-44-4444||EVERYWOMAN^EVE^E^^^^L|JONES|196203520|F|||153 FERNWOOD DR.^^STATESVILLE^OH^35292||(206)3345232|(206)752-121||||AC555444444||67-A4335^OH^20030520\r\
OBR|1|845439^GHH OE|1045813^GHH LAB|1554-5^GLUCOSE|||200202150730||||||||555-55-5555^PRIMARY^PATRICIA P^^^^MD^^LEVEL SEVEN HEALTHCARE, INC.|||||||||F||||||444-44-4444^HIPPOCRATES^HOWARD H^^^^MD\r\
OBX|1|SN|1554-5^GLUCOSE^POST 12H CFST:MCNC:PT:SER/PLAS:QN||^182|mg/dl|70_105|H|||F\r\
OBX|2|FN|1553-5^GLUCOSE^POST 12H CFST:MCNC:PT:SER/PLAS:QN||^182|mg/dl|70_105|H|||F\r";

/// Repetition/sub-component example
pub const REP_SAMPLE_HL7: &str = "\
MSH|^~\\&|GHH LAB|ELAB-3|GHH OE|BLDG4|200202150930||ORU^R01|CNTRL-3456|P|2.4\r\
PID|Field1|Component1^Component2|Component1^Sub-Component1&Sub-Component2^Component3|Repeat1~Repeat2\r";

/// Single-message batch with BHS/BTS
pub const SAMPLE_BATCH: &str = "\
BHS|^~\\&||ABCHS||AUSDHSV|20070101123401||||abchs20070101123401-1\r\
MSH|^~\\&||ABCHS||AUSDHSV|20070101112951||ADT^A04^ADT_A01|12334456778890|P|2.5|||NE|NE|AU|ASCII\r\
EVN|A04|20060705000000\r\
PID|1||0000112234^^^100^A||XXXXXXXXXX^^^^^^S||10131113|1||4|^^RICHMOND^^3121||||1201||||||||1100|||||||||AAA\r\
PD1||2\r\
NK1|1||1||||||||||||||||||2\r\
PV1|1|O||||^^^^^1\r\
BTS|1\r";

/// Two-message batch
pub const SAMPLE_BATCH1: &str = "\
BHS|^~\\&||ABCHS||AUSDHSV|20070101123401||||abchs20070101123401-1\r\
MSH|^~\\&||ABCHS||AUSDHSV|20070101112951||ADT^A04^ADT_A01|12334456778890|P|2.5|||NE|NE|AU|ASCII\r\
EVN|A04|20060705000000\r\
PID|1||0000112234^^^100^A||XXXXXXXXXX^^^^^^S||10131113|1||4|^^RICHMOND^^3121||||1201||||||||1100|||||||||AAA\r\
PD1||2\r\
NK1|1||1||||||||||||||||||2\r\
PV1|1|O||||^^^^^1\r\
MSH|^~\\&||ABCHS||AUSDHSV|20070101112951||ADT^A04^ADT_A01|12334456778891|P|2.5|||NE|NE|AU|ASCII\r\
EVN|A04|20060705000000\r\
PID|1||0000112234^^^100^A||XXXXXXXXXX^^^^^^S||10131113|1||4|^^RICHMOND^^3121||||1201||||||||1100|||||||||AAA\r\
PD1||2\r\
NK1|1||1||||||||||||||||||2\r\
PV1|1|O||||^^^^^1\r\
BTS|2\r";

/// Two messages with no BHS/BTS wrapper
pub const SAMPLE_BATCH2: &str = "\
MSH|^~\\&||ABCHS||AUSDHSV|20070101112951||ADT^A04^ADT_A01|12334456778890|P|2.5|||NE|NE|AU|ASCII\r\
EVN|A04|20060705000000\r\
PID|1||0000112234^^^100^A||XXXXXXXXXX^^^^^^S||10131113|1||4|^^RICHMOND^^3121||||1201||||||||1100|||||||||AAA\r\
PD1||2\r\
NK1|1||1||||||||||||||||||2\r\
PV1|1|O||||^^^^^1\r\
MSH|^~\\&||ABCHS||AUSDHSV|20070101112951||ADT^A04^ADT_A01|12334456778891|P|2.5|||NE|NE|AU|ASCII\r\
EVN|A04|20060705000000\r\
PID|1||0000112234^^^100^A||XXXXXXXXXX^^^^^^S||10131113|1||4|^^RICHMOND^^3121||||1201||||||||1100|||||||||AAA\r\
PD1||2\r\
NK1|1||1||||||||||||||||||2\r\
PV1|1|O||||^^^^^1\r";

/// Complete file with FHS/BHS/MSH and BTS/FTS
pub const SAMPLE_FILE: &str = "\
FHS|^~\\&||ABCHS||AUSDHSV|20070101123401|||abchs20070101123401.hl7|\r\
BHS|^~\\&||ABCHS||AUSDHSV|20070101123401||||abchs20070101123401-1\r\
MSH|^~\\&||ABCHS||AUSDHSV|20070101112951||ADT^A04^ADT_A01|12334456778890|P|2.5|||NE|NE|AU|ASCII\r\
EVN|A04|20060705000000\r\
PID|1||0000112234^^^100^A||XXXXXXXXXX^^^^^^S||10131113|1||4|^^RICHMOND^^3121||||1201||||||||1100|||||||||AAA\r\
PD1||2\r\
NK1|1||1||||||||||||||||||2\r\
PV1|1|O||||^^^^^1\r\
BTS|1\r\
FTS|1\r";

/// Complex ADT^A01 message with insurance segments
pub const SAMPLE_MSH: &str = "\
MSH|^~\\&|HNAM_PM|HNA500|AIG||20131017140041||ADT^A01|Q150084616T145947960|P|2.3\r\
PID|1|2148790^^^MSH_MRN^MR|2148790^^^MSH_MRN^MR~162840^^^MSH_EMPI^CM|3722^0^^MSH_DTC^REFE~184737^0^^IID^DONOR ~Q2147670^0^^MSQ_MRN|RUFUSS^MELLODIAL^^^^^CURRENT||19521129|F|RUFUSS^MELLODIAL^^^^^PREVIOUS|OT|221 CANVIEW AVENUE^66-D^BRONX^NY^10454^USA^HOME^^058||3472444150^HOME~(000)000-0000^ALTERNATE||ENGLISH|M|PEN|O75622322^^^MSH_FIN_NBR^FIN NB|125544697|||HIS|||0\r\
PV1|0001|I|MBN1^MBN1^06|4| 863968||03525^FARP^YONAN|03525^FARP^YONAN|\"\"|NUR|||N|5|| U|03525^FARP^YONAN|I|01|T22~SLF|||||||||||||||||||E||AC|||20140210225300|\"\"\r\
DG1|0001|I9|440.21^ATHEROSCLEROSIS W/INT CLAUDCTN^I9|ATHEROSCLEROSIS W/INT CLAUDCTN|\"\"|A|||||||.00||9\r\
IN1|0001|A10A|A10|HIP COMP MCAID|PO BOX 223^\"\"^NEW YORK^NY^10116^US^^^\"\"||\"\"|\"\"|\"\"|||\"\"|\"\"||C|BENNETT^NELLY|4^SELF|10981226|322-10 GOODLIN AVE^APT B31^FLUSHING^NY^11355^US^^^61|Y|\"\"||||||Y||\"\"||||||||-JNJ45517\r\
IN2||062420044|\"\"|||\"\"||||||||||||||||||60094|\"\"||||||||||||||||||||||||||||||||\r\
IN1|0002|GMED|\"\"|MEDICAID|\"\"|\"\"|\"\"|\"\"|\"\"|||\"\"|\"\"||X|BENNETT^NELLY|4^SELF|10981226|322-10 GOODLIN AVE^APT B31^FLUSHING^NY^11355^US^^^61|\"\"|\"\"||||||\"\"||||||\r\
IN2||062420044|\"\"|||\"\"|||||||||||||||||||\"\"|\"\"||||||||||||||||||||||||||||||||||\"\"\r\
IN1|0003|SLFJ|\"\"|SELF-PAY|\"\"|\"\"|\"\"|\"\"|\"\"|||\"\"|\"\"||P|BENNETT^NELLY|4^SELF|10981226|322-10 GOODLIN AVE^APT B31^FLUSHING^NY^11355^US^^^61|\"\"|\"\"||||||\"\"||||||\r";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_hl7_starts_with_msh() {
        assert!(SAMPLE_HL7.starts_with("MSH"));
    }

    #[test]
    fn test_sample_batch_starts_with_bhs() {
        assert!(SAMPLE_BATCH.starts_with("BHS"));
    }

    #[test]
    fn test_sample_file_starts_with_fhs() {
        assert!(SAMPLE_FILE.starts_with("FHS"));
    }

    #[test]
    fn test_rep_sample_has_repetition() {
        assert!(REP_SAMPLE_HL7.contains("Repeat1~Repeat2"));
    }

    #[test]
    fn test_rep_sample_has_subcomponent() {
        assert!(REP_SAMPLE_HL7.contains("Sub-Component1&Sub-Component2"));
    }
}
