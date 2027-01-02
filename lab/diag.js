(() => {
  const R = window.RTCPeerConnection, t0 = Date.now();
  const say = v => { const m = JSON.stringify({ t: 'note', v: ((Date.now() - t0) / 1000).toFixed(1) + ' ' + v }); if (window.webkit) webkit.messageHandlers.app.postMessage(m); else App.tell(m); };
  const put = IDBObjectStore.prototype.put;
  IDBObjectStore.prototype.put = function (...a) { try { const r = put.apply(this, a); r.addEventListener('error', () => say('put failed ' + r.error)); return r; } catch (e) { say('put threw ' + e); throw e; } };
  window.RTCPeerConnection = class extends R {
    constructor(c) {
      super(c); say('pc ' + JSON.stringify(c));
      this.addEventListener('icecandidate', e => say('candidate ' + (e.candidate ? e.candidate.candidate : 'end')));
      this.addEventListener('icecandidateerror', e => say('candidate error ' + e.errorCode + ' ' + e.errorText));
      for (const n of ['iceconnectionstatechange', 'connectionstatechange', 'icegatheringstatechange']) this.addEventListener(n, () => say(n + ' ' + this.iceConnectionState + ' ' + this.connectionState + ' ' + this.iceGatheringState));
      const stats = async k => { const l = [...(await this.getStats()).values()].filter(x => /candidate|transport/.test(x.type)); say(k + ' ' + JSON.stringify(l.map(x => [x.type, x.state, x.candidateType, x.address || x.ip, x.port, x.requestsSent, x.responsesReceived, x.requestsReceived, x.bytesSent, x.nominated, x.dtlsState]))); };
      setTimeout(() => stats('after 5 s'), 5000); setTimeout(() => stats('after 12 s'), 12000);
    }
    setRemoteDescription(d) { say('remote ' + (d.sdp || '').split('\n').filter(l => /candidate|setup|ice-/.test(l)).join(' ; ')); return super.setRemoteDescription(d); }
    addIceCandidate(c) { say('add ' + JSON.stringify(c)); return super.addIceCandidate(c); }
  };
})();
