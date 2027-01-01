(function(){
  var p=new URLSearchParams(location.search);
  localStorage.setItem('shamwari.devkey','sk_shamwari_mock_ok');
  if(p.get('theme'))localStorage.setItem('shamwari.theme',p.get('theme'));
  var real=window.fetch.bind(window);
  var law={title:'Constitution of Zimbabwe Amendment (No. 20) Act 2013',heading:'Section 49: Right to personal liberty',authority:'Parliament of Zimbabwe',effective_from:'2013-05-22',url:'https://www.parlzim.gov.zw/'};
  var law2=Object.assign({},law,{heading:'Section 50: Rights of arrested and detained persons'});
  var long='**Section 49** gives every person the right to _personal liberty_.\n\n* You may ask why you are held\n* You may ask for a lawyer\n\n1. Stay calm\n2. Say your name\n\n| Right | Section |\n|---|---:|\n| Liberty | 49 |\n| Dignity | 51 |\n\n> No person may be detained without trial.\n\n```\nask: "Why am I held?"\n```';
  window.fetch=function(u,o){
    u=String(u&&u.url||u);
    if(u.indexOf('api.shamwari.ai')<0)return real(u,o);
    if(u.indexOf('/v1/chat/completions')<0)return Promise.resolve(new Response('{"error":"not_found"}',{status:404,headers:{'content-type':'application/json'}}));
    var b=JSON.parse(o.body),q=String(b.messages[b.messages.length-1].content);
    if(/blocked/i.test(q))return Promise.resolve(new Response(JSON.stringify({error:'inference_unavailable',retry:true}),{status:503,headers:{'content-type':'application/json'}}));
    var text=long,sh={tier:'economy',scope:'platform',language:null,grounded:true,truncated:false,inference_path:'gateway',citations:[law,law2]};
    var out={id:'m'+Math.random(),model:'shamwari-economy',choices:[{index:0,message:{role:'assistant',content:text},finish_reason:'stop'}],usage:{prompt_tokens:1,completion_tokens:1,total_tokens:2},shamwari:sh};
    if(!b.stream)return Promise.resolve(new Response(JSON.stringify(out),{headers:{'content-type':'application/json'}}));
    var c=function(d,f,x){return 'data: '+JSON.stringify(Object.assign({id:out.id,object:'chat.completion.chunk',created:1,model:out.model,choices:[{index:0,delta:d,finish_reason:f}]},x||{}))+'\n\n'};
    return Promise.resolve(new Response(c({role:'assistant',content:''},null)+c({content:text},null)+c({},'stop',{usage:out.usage,shamwari:sh})+'data: [DONE]\n\n',{headers:{'content-type':'text/event-stream'}}));
  };
})();
