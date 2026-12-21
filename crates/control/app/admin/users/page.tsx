import { deleteUser, setUserRole, type PageProps } from "@volt/api";
import { ShieldCheck, Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import { useLocale } from "volt-rs/navigation";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { UserAvatar } from "@/components/app/user-avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export const metadata = { title: "Users" };

export default function UsersPage({ data }: PageProps<"/admin/users">) {
  const t = useTranslations("admin.list");
  const locale = useLocale();
  const formatDate = (seconds: number) =>
    new Date(seconds * 1000).toLocaleDateString(locale, { dateStyle: "medium", timeZone: "UTC" });
  const pageHref = (page: number) => `/admin/users?${new URLSearchParams({ q: data.query, page: String(page) })}`;
  const roleAction = (role: string) => (role === "admin" ? t("makeMember") : t("makeAdmin"));
  return (
    <Page title={t("title")} description={t("count", { count: data.total })}>
      <form method="get" className="flex max-w-md gap-2">
        <Input name="q" defaultValue={data.query} placeholder={t("search")} aria-label={t("search")} />
        <Button type="submit" variant="outline">
          {t("searchButton")}
        </Button>
      </form>
      <div className="overflow-hidden rounded-2xl border bg-card [&_:is(td,th):first-child]:pl-4 [&_:is(td,th):last-child]:pr-4">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>{t("user")}</TableHead>
              <TableHead>{t("role")}</TableHead>
              <TableHead className="hidden @2xl:table-cell">{t("joined")}</TableHead>
              <TableHead className="text-right">{t("actions")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {data.users.map((user) => (
              <TableRow key={user.id}>
                {/* max-w-0 with w-full: the cell takes what the others leave, so a long address truncates. */}
                <TableCell className="w-full max-w-0">
                  <div className="flex items-center gap-3">
                    <UserAvatar user={user} size="sm" />
                    <div className="min-w-0">
                      <p className="truncate font-medium">{user.name}</p>
                      <p className="truncate text-xs text-muted-foreground" title={user.email}>
                        {user.email}
                        {!user.emailVerified && ` · ${t("unconfirmed")}`}
                      </p>
                    </div>
                  </div>
                </TableCell>
                <TableCell>
                  <Badge variant={user.role === "admin" ? "default" : "secondary"}>{t(`roles.${user.role}`)}</Badge>
                </TableCell>
                <TableCell className="hidden text-muted-foreground @2xl:table-cell">{formatDate(user.createdAt)}</TableCell>
                <TableCell>
                  {user.id !== data.viewer.id && (
                    <div className="flex justify-end gap-1">
                      <Form action={setUserRole}>
                        <input type="hidden" name="id" value={user.id} />
                        <input type="hidden" name="role" value={user.role === "admin" ? "member" : "admin"} />
                        <Button type="submit" variant="ghost" size="sm" title={roleAction(user.role)}>
                          <ShieldCheck aria-hidden="true" />
                          <span className="@max-2xl:sr-only">{roleAction(user.role)}</span>
                        </Button>
                      </Form>
                      <Form action={deleteUser}>
                        <input type="hidden" name="id" value={user.id} />
                        <Button type="submit" variant="ghost" size="sm" className="text-danger" title={t("delete")}>
                          <Trash2 aria-hidden="true" />
                          <span className="@max-2xl:sr-only">{t("delete")}</span>
                        </Button>
                      </Form>
                    </div>
                  )}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      <Pager page={data.page} pages={data.pages} href={pageHref} />
    </Page>
  );
}
