//! Specialized GBA sample loop. Cache the stereo PSG mix only while the
//! pinned oscillator code cannot change its output OR any internal state.
//! Still computes every output sample, preserving the serialized buffers.
use super::Result;
const HELPER: &str = r#"
static inline bool skimStablePsg(const struct GBAudio *p,int32_t end){
    if(!p->enable)return true;
    // Clocks are modulo 2^32. Reject large or wrapped differences, including
    // mGBA's periodic stale-channel refresh even for an inaudible channel.
    uint32_t a=(uint32_t)end-p->ch1.lastUpdate,b=(uint32_t)end-p->ch2.lastUpdate;
    if(a>0x40000000 || b>0x40000000)return false;
    if(p->playingCh1 && p->ch1.envelope.dead!=2 && a>=4u*(2048-p->ch1.control.frequency)*p->timingFactor)return false;
    if(p->playingCh2 && p->ch2.envelope.dead!=2 && b>=4u*(2048-p->ch2.control.frequency)*p->timingFactor)return false;
    if(p->playingCh3){
        int32_t distance=(int32_t)((uint32_t)end-p->ch3.nextUpdate);
        if(distance>=0 || distance<INT_MIN+2048)return false;
    }
    if(p->playingCh4){
        uint32_t period=(p->ch4.ratio?2u*p->ch4.ratio:1u)<<p->ch4.frequency;
        period*=8*p->timingFactor;
        if((uint32_t)end-p->ch4.lastEvent>=period || period>INT_MAX)return false;
    }
    return true;
}
static inline bool skimAudioBatch(struct GBAAudio *a,int32_t now){
    int step=a->sampleInterval, max=2<<GBARegisterSOUNDBIASGetResolution(a->soundbias);
    int first=a->sampleIndex;
    if(a->mixer || a->psg.p || a->psg.style!=GB_AUDIO_GBA || first<0 || first>=max ||
       step<=0 || max*step!=SAMPLE_INTERVAL)return false;
    int32_t elapsed=(int32_t)((uint32_t)now-a->lastSample);
    if(elapsed<SAMPLE_INTERVAL || elapsed>INT_MAX-2048 || first+1>=max)return false;
    // If all channels are unchanged over this entire batch we need one mix,
    // not one oscillator update and one stereo routing pass for each tick.
    int32_t end=(int32_t)((uint32_t)a->lastSample+SAMPLE_INTERVAL-step);
    if(!skimStablePsg(&a->psg,end))return false;
    int16_t left=0,right=0;
    GBAudioSamplePSG(&a->psg,&left,&right);
    left>>=4-a->volume;right>>=4-a->volume;
    int al=!a->externalMixing&&!a->forceDisableChA&&a->chALeft;
    int ar=!a->externalMixing&&!a->forceDisableChA&&a->chARight;
    int bl=!a->externalMixing&&!a->forceDisableChB&&a->chBLeft;
    int br=!a->externalMixing&&!a->forceDisableChB&&a->chBRight;
    for(int k=first;k<max;k++){
        int va=a->chA.samples[k]*(a->volumeChA?4:2);
        int vb=a->chB.samples[k]*(a->volumeChB?4:2);
        a->currentSamples[k].left=_applyBias(a,(int16_t)(left+al*va+bl*vb));
        a->currentSamples[k].right=_applyBias(a,(int16_t)(right+ar*va+br*vb));
    }
    a->lastSample+=SAMPLE_INTERVAL;a->sampleIndex=0;
    return true;
}
"#;
pub(super) fn prepare(s: &mut String) -> Result<()> {
    let head = "void GBAAudioSample(struct GBAAudio* audio, int32_t timestamp) {";
    let pos = s.find(head).ok_or("GBA sample callback not found")?;
    s.insert_str(
        pos + head.len(),
        "\n\tif (skimAudioBatch(audio,timestamp)) return;",
    );
    s.insert_str(pos, HELPER);
    Ok(())
}
