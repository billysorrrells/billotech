-- Billo Hustle machines — Billo Binder (Supabase hnzekejoaamsnmtqtwie)
-- Leads live in the existing public.biz_leads (plan_slug='hustle'). Earn posts in public.hustle_posts.
-- Billy-only RPCs via deck_is_billy(). Two pg_cron jobs registered in deck_automations.

create table if not exists public.hustle_posts(
  id uuid primary key default gen_random_uuid(),
  posted date default current_date, campaign text, url text,
  status text default 'posted', views bigint default 0, payout numeric default 0,
  created_at timestamptz default now(), updated_at timestamptz default now());
alter table public.hustle_posts enable row level security;
revoke all on public.hustle_posts from anon, authenticated;

create or replace function public.hustle_due(d jsonb) returns date language sql immutable as $$
  select case when coalesce(d->>'next_due','') ~ '^\d{4}-\d{2}-\d{2}$' then (d->>'next_due')::date end $$;

create or replace function public.hustle_board() returns jsonb
language plpgsql security definer set search_path=public,extensions as $$
declare r jsonb;
begin
  if not deck_is_billy() then raise exception 'Billy only'; end if;
  select jsonb_build_object(
   'leads',coalesce((select jsonb_agg(jsonb_build_object('id',id,'b',org,'c',name,'email',email,'phone',phone,'st',status,'q',coalesce(est_value,0),
        'p',coalesce((detail->>'paid')::numeric,0),'n',detail->>'next_step','due',detail->>'next_due','flag',coalesce((detail->>'due')::boolean,false),
        'cat',detail->>'category','web',detail->>'website','pitch',detail->>'pitch','src',source) order by created_at)
      from biz_leads where plan_slug='hustle'),'[]'),
   'posts',coalesce((select jsonb_agg(to_jsonb(h) order by posted desc) from hustle_posts h),'[]'),
   'log',coalesce((select jsonb_agg(jsonb_build_object('at',at,'actor',actor,'action',action,'detail',detail) order by at desc) from (select * from deck_log where target='hustle' order by at desc limit 12) l),'[]'))
  into r;
  return r;
end $$;

create or replace function public.hustle_save_lead(p jsonb) returns uuid
language plpgsql security definer set search_path=public,extensions as $$
declare v_id uuid := nullif(p->>'id','')::uuid; d jsonb;
begin
  if not deck_is_billy() then raise exception 'Billy only'; end if;
  d := jsonb_strip_nulls(jsonb_build_object('paid',coalesce((p->>'p')::numeric,0),'next_step',p->>'n','next_due',nullif(p->>'due',''),
        'category',p->>'cat','website',p->>'web','pitch',p->>'pitch','due',false));
  if v_id is not null and exists(select 1 from biz_leads where id=v_id and plan_slug='hustle') then
    update biz_leads set org=p->>'b', name=p->>'c', email=coalesce(p->>'email',email), phone=coalesce(p->>'phone',phone),
      status=coalesce(nullif(p->>'st',''),status), est_value=coalesce((p->>'q')::numeric,0), detail=coalesce(detail,'{}')||d where id=v_id;
  else
    insert into biz_leads(plan_slug,kind,org,name,email,phone,city,status,est_value,detail,source)
    values('hustle','ad_client',p->>'b',p->>'c',p->>'email',p->>'phone','Houston',coalesce(nullif(p->>'st',''),'lead'),coalesce((p->>'q')::numeric,0),d,coalesce(p->>'src','billo-hustle page'))
    returning id into v_id;
  end if;
  insert into deck_log(actor,target,action,detail) values('billy','hustle','lead_saved',jsonb_build_object('id',v_id,'business',p->>'b','stage',p->>'st'));
  return v_id;
end $$;

create or replace function public.hustle_delete_lead(p_id uuid) returns void
language plpgsql security definer set search_path=public as $$
begin
  if not deck_is_billy() then raise exception 'Billy only'; end if;
  delete from biz_leads where id=p_id and plan_slug='hustle';
end $$;

create or replace function public.hustle_save_post(p jsonb) returns uuid
language plpgsql security definer set search_path=public as $$
declare v_id uuid := nullif(p->>'id','')::uuid;
begin
  if not deck_is_billy() then raise exception 'Billy only'; end if;
  if v_id is not null and exists(select 1 from hustle_posts where id=v_id) then
    update hustle_posts set posted=coalesce(nullif(p->>'posted','')::date,posted), campaign=p->>'campaign', url=p->>'url',
      status=coalesce(nullif(p->>'status',''),status), views=coalesce((p->>'views')::bigint,0), payout=coalesce((p->>'payout')::numeric,0), updated_at=now() where id=v_id;
  else
    insert into hustle_posts(posted,campaign,url,status,views,payout)
    values(coalesce(nullif(p->>'posted','')::date,current_date),p->>'campaign',p->>'url',coalesce(nullif(p->>'status',''),'posted'),coalesce((p->>'views')::bigint,0),coalesce((p->>'payout')::numeric,0))
    returning id into v_id;
  end if;
  return v_id;
end $$;

create or replace function public.hustle_delete_post(p_id uuid) returns void
language plpgsql security definer set search_path=public as $$
begin
  if not deck_is_billy() then raise exception 'Billy only'; end if;
  delete from hustle_posts where id=p_id;
end $$;

-- Machine: follow-up sweep (hourly)
create or replace function public.hustle_sweep() returns int
language plpgsql security definer set search_path=public as $$
declare n_set int; n_due int; today date := (now() at time zone 'America/Chicago')::date;
begin
  update biz_leads set detail=coalesce(detail,'{}')||jsonb_build_object('next_due',to_char(today+3,'YYYY-MM-DD'))
   where plan_slug='hustle' and status in ('demo','quoted','deposit','delivered') and hustle_due(detail) is null;
  get diagnostics n_set = row_count;
  update biz_leads set detail=detail||'{"due":true}'
   where plan_slug='hustle' and status not in ('paid','lost') and hustle_due(detail) <= today and not coalesce((detail->>'due')::boolean,false);
  get diagnostics n_due = row_count;
  if n_set+n_due>0 then
    insert into deck_log(actor,target,action,detail) values('cron:hustle-followup-sweep','hustle','sweep',jsonb_build_object('dates_set',n_set,'newly_due',n_due));
  end if;
  return n_due;
end $$;

-- Machine: morning money digest (daily)
create or replace function public.hustle_digest() returns jsonb
language plpgsql security definer set search_path=public as $$
declare r jsonb;
begin
  select jsonb_build_object(
    'open_deals',count(*) filter (where status not in ('paid','lost')),
    'quoted_unpaid',coalesce(sum(est_value-coalesce((detail->>'paid')::numeric,0)) filter (where status not in ('paid','lost','lead')),0),
    'paid',coalesce(sum(coalesce((detail->>'paid')::numeric,0)),0),
    'due_today',count(*) filter (where coalesce((detail->>'due')::boolean,false) and status not in ('paid','lost')),
    'new_leads_24h',count(*) filter (where created_at > now()-interval '24 hours'),
    'earn_payouts',(select coalesce(sum(payout),0) from hustle_posts))
  into r from biz_leads where plan_slug='hustle';
  insert into deck_log(actor,target,action,detail) values('cron:hustle-daily-digest','hustle','digest',r);
  return r;
end $$;

revoke all on function public.hustle_board(), public.hustle_save_lead(jsonb), public.hustle_delete_lead(uuid), public.hustle_save_post(jsonb), public.hustle_delete_post(uuid), public.hustle_sweep(), public.hustle_digest() from public, anon;
grant execute on function public.hustle_board(), public.hustle_save_lead(jsonb), public.hustle_delete_lead(uuid), public.hustle_save_post(jsonb), public.hustle_delete_post(uuid) to authenticated;

insert into biz_leads(plan_slug,kind,org,name,city,status,est_value,detail,source)
select 'hustle','ad_client',v.b,v.c,'Houston',v.st,0,jsonb_build_object('next_step',v.n,'next_due',to_char((now() at time zone 'America/Chicago')::date+1,'YYYY-MM-DD'),'category',v.cat),'billo-hustle seed'
from (values ('Grooves of Houston','Felicia','demo','Make sample brunch / comedy-night ad','venue'),
             ('Hookahs & Ash','','demo','Make sample lounge ad','lounge'),
             ('Great Scott Real Estate','Todd Scott','lead','Pitch listing videos','real estate'),
             ('Wireworks','Reggie','lead','Pitch brand spot','contractor')) v(b,c,st,n,cat)
where not exists(select 1 from biz_leads where plan_slug='hustle');

select cron.schedule('hustle-followup-sweep','17 * * * *','select public.hustle_sweep()');
select cron.schedule('hustle-daily-digest','41 12 * * *','select public.hustle_digest()');
insert into deck_automations(jobname,target,label,what) values
 ('hustle-followup-sweep','hustle','Hustle · follow-up sweep','Every hour: gives every demo/quoted deal a follow-up date and flags any deal whose next step is due, so nothing goes cold.'),
 ('hustle-daily-digest','hustle','Hustle · morning money digest','Every day at 6:41 am Houston time: totals open deals, money owed, money paid, follow-ups due and new leads into the deck feed.');
select public.hustle_sweep();
